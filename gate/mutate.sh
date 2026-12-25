#!/bin/bash
# Plants small bugs in the modules that hold data, one at a time, and runs the tests on each. Exits
# with 1 if one goes unnoticed and is not in `survivors.tsv`, or if that list is out of date.
#
#   gate/mutate.sh [TEXT]     only bugs whose path, function or line contain TEXT
#
# JOBS is how many run at once, 4 by default. Each needs a core or two, and up to 8 GiB. OUT is the
# directory for verdicts and for what the tests printed. Bugs that have a verdict there are not run
# again, so a run that was cut short goes on where it was. Every job has a copy of the repository in
# TMPDIR, which is fastest in memory: TMPDIR=/dev/shm.
#
# This only runs tools. `mutants.blood` decides what to plant and what may survive.
set -euo pipefail

cd "$(dirname "$(realpath "$0")")/.."
root=$PWD
out=${OUT:-$(mktemp -d)}
mkdir -p "$out/logs"
copies=$(mktemp -d)
trap 'rm -rf "$copies"' EXIT

export BLOOD_TEST_TIMEOUT_MS=${BLOOD_TEST_TIMEOUT_MS:-120000}
# A bug can make a loop endless, and one that grows a list would take all memory.
limited() { (ulimit -v 16777216 && timeout 600 blood test --fail-fast "$@"); }
# Prints what the tests say. The release build is much faster, but refuses the tests that a fuzzer
# can drive. Those run in the development build. Fails if any other test was refused.
tests() {
    limited engine/tests/fuzz_tests.blood disk/tests/fuzz_tests.blood embed/fuzz_tests.blood ||
        return 1
    local said
    said=$(limited --release . 2>&1) && { echo "$said"; return; }
    echo "$said"
    local fuzzed
    fuzzed=$(grep -c '^refused .*require VM execution$' <<< "$said") || return 1
    grep -q "^listed=.* failed=0 .* refused=$fuzzed\\b" <<< "$said"
}

# Runs that share a store wait for each other, so each copy gets its own.
export BLOOD_DB=$copies/store
blood build xf.gate.main -o "$copies/gate" > /dev/null
# So that the first run of each copy finds its verdicts, and to be sure that the tests pass at all.
tests > "$out/logs/clean" 2>&1 || { cat "$out/logs/clean"; exit 1; }

"$copies/gate" mutants > "$copies/mutants"
# Numbers from an older version of the code mean other bugs.
cmp --quiet "$copies/mutants" "$out/mutants" || rm -f "$out/verdicts"
cp "$copies/mutants" "$out/mutants"
grep -F -- "${1:-}" "$out/mutants" | cut -d ' ' -f 1 > "$out/wanted" || true
touch "$out/verdicts"
cut -d ' ' -f 1 "$out/verdicts" | grep -vxF -f - "$out/wanted" > "$out/left" || true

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
    while number=$(flock "$copies/lock" sh -c "head -n 1 $out/left; sed -i 1d $out/left"); do
        [ -n "$number" ] || break
        try "$number"
        rm -rf "${TMPDIR:?}"/*
    done
}

gate=$copies/gate
for job in $(seq "${JOBS:-4}"); do
    git clone --quiet "$root" "$copies/$job"
    # What is not committed counts too.
    git ls-files --cached --others --exclude-standard | rsync -a --files-from=- . "$copies/$job/"
    (cd "$copies/$job" && git add -A && git -c user.name=mutate -c user.email=mutate@invalid \
        -c core.hooksPath=/dev/null commit --quiet --allow-empty -m "What is being tested")
    cp -r "$copies/store" "$copies/store$job"
    work "$job" &
done
wait
"$copies/gate" verdicts "$out/verdicts"
