#!/bin/bash
# Fuzzes everything that decodes bytes from outside, guided by coverage, for as long as you say:
#
#   trial/fuzz.sh 900 [/tmp/xf-fuzz]
#
# Each test in a `fuzz_tests.blood` that takes a seed gets that many seconds, and they run at once.
# A failure prints a token, and `blood test DIRECTORY --replay TOKEN` runs that case again.
set -euo pipefail
seconds=$1 logs=${2:-/tmp/xf-fuzz}
cd "$(dirname "$0")/.."
mkdir -p "$logs"
blood check --db "$logs/base.store" > /dev/null
trap 'rm -rf "$logs/base.store"' EXIT

runs=() names=()
while IFS=: read -r file line; do
    name=$(sed -E 's/^test "([^"]*)".*/\1/' <<< "$line")
    log=$logs/${name//[^a-z]/_}.log
    # Runs that share a store wait for each other, so each has its own.
    rm -rf "$log.store"
    cp -a "$logs/base.store" "$log.store"
    blood test --db "$log.store" "$(dirname "$file")" --fuzz "${seconds}s" -k "$name" \
        > "$log" 2>&1 &
    runs+=($!) names+=("$log")
done < <(grep -HE '^test ".*" \(' ./*/fuzz_tests.blood ./*/tests/fuzz_tests.blood)
[ ${#runs[@]} -gt 0 ] || { echo "no fuzz tests"; exit 1; }

failed=0
for i in "${!runs[@]}"; do
    status=0
    wait "${runs[$i]}" || status=$?
    rm -rf "${names[$i]}.store"
    [ $status != 0 ] || continue
    failed=1
    echo "FAILED: ${names[$i]}"
    tail -n 20 "${names[$i]}"
done
[ $failed = 0 ] && echo "${#runs[@]} tests, $seconds seconds each: nothing found. Logs in $logs"
exit $failed
