#!/bin/bash
# Runs the simulator on COUNT seeds from START, or until SECONDS have passed:
#
#   trial/simulate.sh START:COUNT [SECONDS]
#
# Each failure prints `XF_SIMULATE=SEED:1`. With that set, the same command as below runs that seed
# alone. If the store traps instead, this halves the range until one seed is left.
set -euo pipefail
start=${1%:*} count=${1#*:} seconds=${2:-1000000000}
cd "$(dirname "$0")/.."
title="simulation: whatever the order of turns, stores and their readers are right"
log=$(mktemp)
trap 'rm -f "$log"' EXIT
blood check > /dev/null

run() {
    XF_SIMULATE=$1:$2 blood test --release disk/tests/simulation_tests.blood -k "$title" --seed 0 \
        --timeout="xf.disk.$title=3600" > "$log" 2>&1
}

while [ "$count" -gt 0 ] && [ $SECONDS -lt "$seconds" ]; do
    batch=$((count < 20000 ? count : 20000))
    if ! run "$start" "$batch"; then
        while ! grep -q 'XF_SIMULATE=[0-9]' "$log" && [ "$batch" -gt 1 ]; do
            half=$((batch / 2))
            if run "$start" "$half"; then
                start=$((start + half)) batch=$((batch - half))
                if run "$start" "$batch"; then
                    echo "FAILED once near seed $start, but not again"
                    exit 1
                fi
            else
                batch=$half
            fi
        done
        echo "FAILED from seed $start:"
        cat "$log"
        exit 1
    fi
    start=$((start + batch)) count=$((count - batch))
    echo "all right up to seed $start, after $SECONDS s"
done
