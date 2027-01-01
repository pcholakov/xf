#!/bin/bash
# Plants small bugs in the modules that hold data, one at a time, and runs the tests on each. Exits
# with 1 for an unlisted survivor, a stale survivor entry, a failed worker or a missing verdict.
#
#   gate/mutate.sh [TEXT]     only bugs whose path, function or line contain TEXT
#
# JOBS is how many run at once, 4 by default. Each needs a core or two, and up to 8 GiB. OUT is the
# directory for verdicts and for what the tests printed. Bugs that have a verdict there are not run
# again, so a run that was cut short goes on where it was. SHARD=I/N splits the files across N
# balanced shards (keeping each file whole) and runs shard I (1..N). Every job has a copy of the
# repository in TMPDIR, which is fastest in memory: TMPDIR=/dev/shm.
#
# This only runs tools. `mutants.blood` decides what to plant and what may survive.
set -euo pipefail

if [ -n "${SHARD:-}" ]; then
    if [[ ! $SHARD =~ ^[0-9]+/[0-9]+$ ]]; then
        echo "mutate: SHARD must be INDEX/TOTAL, got $SHARD" >&2
        exit 2
    fi
    shard_index=${SHARD%/*} shard_total=${SHARD#*/}
    if [ "$shard_total" -lt 1 ] || [ "$shard_index" -lt 1 ] ||
        [ "$shard_index" -gt "$shard_total" ]; then
        echo "mutate: SHARD out of range: $SHARD" >&2
        exit 2
    fi
fi

cd "$(dirname "$(realpath "$0")")/.."
root=$PWD
out=${OUT:-$(mktemp -d)}
mkdir -p "$out/logs"
out=$(realpath "$out")
copies=$(mktemp -d)
trap 'rm -rf "$copies"' EXIT

# Heavy test files that run much faster compiled with `--release`; the rest (including `@budget`
# and fuzz tests) run in `--dev`, matching `gate/run.sh`.
release_tests=(
    engine/tests/stall_tests.blood
    engine/config_tests.blood
    disk/export_tests.blood
    disk/store_tests.blood
    disk/tests/simulation_tests.blood
    disk/tests/every_order_tests.blood
    disk/tests/faulty_disk_tests.blood
    disk/tests/export_conformance_tests.blood
)
for path in "${release_tests[@]}"; do
    [ -f "$path" ] || { echo "mutate: heavy test file $path is missing" >&2; exit 1; }
done
dev_tests=()
while IFS= read -r path; do
    is_release=0
    for heavy in "${release_tests[@]}"; do
        if [ "$path" = "$heavy" ]; then is_release=1; break; fi
    done
    [ "$is_release" -eq 0 ] || continue
    dev_tests+=("$path")
done < <(find engine disk embed gate trial -name '*_tests.blood' | sort)

export BLOOD_TEST_TIMEOUT_MS=${BLOOD_TEST_TIMEOUT_MS:-120000}
# A bug can make a loop endless, and one that grows a list would take all memory.
limited() { (ulimit -v 16777216 && timeout "${TEST_TIMEOUT:-600}" blood test --fail-fast "$@"); }
# Runs the fast `--dev` suite first so most mutants fail in seconds without touching `--release`.
tests() {
    limited "${dev_tests[@]}" && limited --release "${release_tests[@]}"
}

# Runs that share a store wait for each other, so each copy gets its own.
export BLOOD_DB=$copies/store
blood check > /dev/null
blood build xf.gate.main -o "$copies/gate" > /dev/null
# So that the first run of each copy finds its verdicts, and to be sure that the tests pass at all.
baseline_start=$SECONDS
TEST_TIMEOUT=${BASELINE_TIMEOUT:-1800} tests > "$out/logs/clean" 2>&1 ||
    { cat "$out/logs/clean"; exit 1; }
echo "mutate: clean baseline took $((SECONDS - baseline_start))s"

"$copies/gate" mutants > "$copies/mutants"
# Numbers from an older version of the code mean other bugs.
cmp --quiet "$copies/mutants" "$out/mutants" || rm -f "$out/verdicts"
cp "$copies/mutants" "$out/mutants"
if [ -z "${1:-}" ]; then
    cp "$out/mutants" "$copies/matched"
else
    MUTANT_FILTER=$1 awk 'index($0, ENVIRON["MUTANT_FILTER"])' \
        "$out/mutants" > "$copies/matched"
fi
if [ -z "${SHARD:-}" ]; then
    cut -d ' ' -f 1 "$copies/matched" > "$out/wanted"
else
    awk -v index_want="$shard_index" -v total="$shard_total" '
        BEGIN { FS = "\t" }
        {
            split($1, head, " ")
            n++
            ids[n] = head[1]
            paths[n] = head[3]
            if (!(head[3] in count)) { flist[++fcount] = head[3] }
            count[head[3]]++
        }
        END {
            for (i = 1; i <= fcount; i++) {
                best = i
                for (j = i + 1; j <= fcount; j++) {
                    a = flist[j]; b = flist[best]
                    if (count[a] > count[b] || (count[a] == count[b] && a < b)) best = j
                }
                tmp = flist[i]; flist[i] = flist[best]; flist[best] = tmp
            }
            for (i = 1; i <= fcount; i++) {
                p = flist[i]; pick = 1
                for (s = 2; s <= total; s++) {
                    if (load[s] + 0 < load[pick] + 0) pick = s
                }
                shard_of[p] = pick
                load[pick] += count[p]
            }
            for (i = 1; i <= n; i++) {
                if (shard_of[paths[i]] == index_want) print ids[i]
            }
        }
    ' "$copies/matched" > "$out/wanted"
fi
touch "$out/verdicts"

without_verdicts() {
    awk 'FILENAME == ARGV[1] { done[$1] = 1; next } !($1 in done)' "$out/verdicts" "$out/wanted"
}

without_verdicts > "$out/left"

try() {
    local number=$1 verdict=caught
    git checkout --quiet .
    "$gate" plant "$number"
    if ! blood check > "$out/logs/$number" 2>&1; then
        verdict=invalid
    # A test that sometimes fails would hide a bug that no other notices, so one failure is too few.
    elif tests > "$out/logs/$number" 2>&1 || tests > "$out/logs/$number" 2>&1; then
        verdict=survived
    fi
    echo "$number $verdict" >> "$out/verdicts" # One short write, so jobs do not mix.
    echo "$number $verdict"
}

work() {
    cd "$copies/$1"
    export TMPDIR="$copies/tmp$1" BLOOD_DB="$copies/store$1"
    mkdir "$TMPDIR"
    local number
    while :; do
        number=$(flock "$copies/lock" sh -c 'head -n 1 "$1" && sed -i 1d "$1"' sh "$out/left")
        [ -n "$number" ] || break
        try "$number"
        rm -rf "${TMPDIR:?}"/*
    done
}

gate=$copies/gate
pids=()
for job in $(seq "${JOBS:-4}"); do
    git clone --quiet "$root" "$copies/$job"
    # What is not committed counts too.
    git ls-files --cached --others --exclude-standard | rsync -a --files-from=- . "$copies/$job/"
    (cd "$copies/$job" && git add -A && git -c user.name=mutate -c user.email=mutate@invalid \
        -c core.hooksPath=/dev/null commit --quiet --allow-empty -m "What is being tested")
    cp -r "$copies/store" "$copies/store$job"
    work "$job" &
    pids+=("$!")
done
failed=0
for pid in ${pids[@]+"${pids[@]}"}; do
    wait "$pid" || { echo "mutate: worker $pid failed" >&2; failed=1; }
done
[ "$failed" -eq 0 ] || exit 1
if [ -s "$out/left" ]; then
    echo "mutate: jobs left in $out/left" >&2
    exit 1
fi
missing=$(without_verdicts)
if [ -n "$missing" ]; then
    printf 'mutate: missing verdicts for mutants\n%s\n' "$missing" >&2
    exit 1
fi
"$copies/gate" verdicts "$out/verdicts"
