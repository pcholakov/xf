#!/bin/bash
# Shows which checks notice which mistakes. Plants the faults in planted/ in copies of the
# repository, one in each, and runs every check on it, also after one has failed.
#
#   planted.sh OUT [FAULT...]     by default all of them, and `none`, which every check must pass
#
# OUT gets a line in `table.tsv` for each fault and check: whether the check failed, after how many
# seconds, and what it said first. What is there already is not run again. JOBS copies run at once,
# 3 by default, with 5 CPUs and 12 GiB of memory each. CHECKS says which checks to run, and
# SECONDS_EACH how long the simulator and `cases` may look for a fault. `disk`, which is left out by
# default, is `soak/small.sh disk` for 10 minutes. The patches say what they do. Changes
# that are not committed are left out.
#
# `soak/planted.sh` is about leaks and extra work, which only the soak can see.
set -euo pipefail
[ $# -ge 1 ] || { sed -n '5p' "$0" >&2; exit 2; }
mkdir -p "$1/logs"
out=$(realpath "$1") here=$(cd "$(dirname "$0")" && pwd)
shift
root=$(git -C "$here" rev-parse --show-toplevel)
read -ra checks <<< "${CHECKS:-tests rust simulator cases crash soak}"
each=${SECONDS_EACH:-180}
faults=("$@")
if [ $# = 0 ]; then
    faults=(none)
    for path in "$here"/planted/*.patch; do faults+=("$(basename "$path" .patch)"); done
fi
copies=$(mktemp -d "${TMPDIR:-/dev/shm}/xf-planted.XXXXXX")
trap 'rm -rf "$copies"' EXIT
touch "$out/table.tsv"

# Each is run in a copy, and fails if it noticed something.
check() {
    case $1 in
        tests)
            blood test engine/tests/fuzz_tests.blood disk/tests/fuzz_tests.blood \
                embed/fuzz_tests.blood || return 1
            # The release build refuses the tests that a fuzzer can drive, which ran just now.
            blood test --release . > "$2/tests" 2>&1 || true
            cat "$2/tests"
            grep -qE '^(ok )?listed=.* passed=[1-9][0-9]* failed=0 ' "$2/tests"
            ;;
        rust) (cd rust && cargo test --quiet --release) ;;
        simulator) trial/simulate.sh 1:1000000000 "$each" ;;
        cases)
            (cd trial/soak && cargo build --quiet --release --features small) || return 1
            trial/soak/target/release/xf-soak cases dir="$2/cases" \
                jobs="${CASE_JOBS:-4}" seconds="$each"
            ;;
        crash)
            mkdir -p "$2/program"
            blood build xf.trial.main -o "$2/program/trial" > /dev/null || return 1
            docker run --rm --device /dev/fuse --cap-add SYS_ADMIN \
                --security-opt apparmor=unconfined -v "$2/program:/program:ro" \
                -v "$PWD/trial/crash.sh:/crash.sh:ro" xf-lazyfs /crash.sh 60 20000 1
            ;;
        soak) trial/soak/small.sh soak "$2/soak" ;;
        disk) MINUTES=10 trial/soak/small.sh disk "$2/disk" ;;
    esac
}

# What a check said when it failed, in one line.
said() {
    { grep -m 1 -aE 'FAILED|^ *fail |panicked|[0-9]+ [ab]: |supervisor: |differ' "$1" ||
        tail -n 1 "$1"; } | tr '\t' ' ' | cut -c 1-300
}

try() {
    local fault=$1 copy=$copies/$1 name verdict from
    git clone -q "$root" "$copy"
    cd "$copy"
    [ "$fault" = none ] || git apply "$here/planted/$fault.patch"
    export BLOOD_DB=$copies/$fault.store
    # Stage the workspace once so per-package test invocations see shared test helpers.
    blood check > /dev/null 2>&1 || true
    for name in "${checks[@]}"; do
        ! grep -q "^$fault"$'\t'"$name"$'\t' "$out/table.tsv" || continue
        mkdir "$copies/$fault.$name"
        verdict=passed from=$SECONDS
        timeout 2400 bash -c "$(declare -f check); each=$each; check $name $copies/$fault.$name" \
            > "$out/logs/$fault.$name" 2>&1 || verdict=noticed
        printf '%s\t%s\t%s\t%s\t%s\n' "$fault" "$name" "$verdict" $((SECONDS - from)) \
            "$([ $verdict = passed ] || said "$out/logs/$fault.$name")" >> "$out/table.tsv"
        # The replicas of a soak that failed may still be writing, until they see that it is over.
        until rm -rf "${copies:?}/$fault.$name" 2> /dev/null; do sleep 1; done
    done
    rm -rf "$copy" "$copies/$fault.store"
}

docker build -q -t xf-lazyfs - < "$here/lazyfs.Dockerfile" > /dev/null
for fault in "${faults[@]}"; do
    while [ "$(jobs -rp | wc -l)" -ge "${JOBS:-3}" ]; do wait -n; done
    (try "$fault") &
done
wait
sort "$out/table.tsv" | awk -F'\t' '
    { printf "%-12s %-10s %-8s %5d s  %s\n", $1, $2, $3, $4, substr($5, 1, 110) }
    $1 == "none" && $3 != "passed" { wrong = 1 }
    END { exit wrong }'
