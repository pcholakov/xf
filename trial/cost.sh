#!/bin/bash
# What a call costs from Rust, beside the same call inside Blood:
#
#   trial/cost.sh [COUNT]
#
# Prints instructions and heap allocations for each call, as Markdown. They come from two runs under
# Valgrind, one with twice as many calls as the other, so what is only done once does not count.
# Unlike time, they are nearly the same on a busy machine. Rust only counts its own allocations.
#
# `reader-*` gets a key through a `Reader`, and `fresh-*` through a snapshot taken for that one key.
# `scan` goes through 20,000 pairs. `examples/cost.rs` and `cost.blood` say what the others do.
set -euo pipefail
count=${1:-2000}
cd "$(dirname "$0")/.."
scratch=$(mktemp -d "${XF_COST_DIR:-/dev/shm}/xf-cost.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

blood build xf.trial.main -o "$scratch/trial" > "$scratch/build" ||
    { cat "$scratch/build"; exit 1; }
(cd rust && cargo build --quiet --release --example cost)
rust=${CARGO_TARGET_DIR:-rust/target}/release/examples/cost

# Instructions, nanoseconds, allocations and the sum of what was read.
run() { # CALL COUNT COMMAND...
    local call=$1 calls=$2
    shift 2
    rm -rf "$scratch/store"
    valgrind --tool=callgrind --callgrind-out-file=/dev/null "$@" "$scratch/store" "$call" \
        "$calls" > "$scratch/out" 2> "$scratch/err" || { cat "$scratch/err" >&2; exit 1; }
    echo "$(awk '/Collected/ { print $4 }' "$scratch/err") $(cat "$scratch/out")"
}

each() { # CALL COUNT COMMAND...
    local call=$1 calls=$2 once twice
    shift 2
    once=$(run "$call" "$calls" "$@")
    twice=$(run "$call" $((2 * calls)) "$@")
    echo "$once $twice" | awk -v n="$calls" '{ printf "%.0f %.2f %s\n", ($5-$1)/n, ($7-$3)/n, $8 }'
}

echo "| Call | Blood | Rust | More | Allocations in Blood | in Rust |"
echo "|---|---|---|---|---|---|"
for call in table memtable merge scan apply {reader,fresh}-{table,memtable}; do
    calls=$count
    [ $call != scan ] || calls=$((count / 500 + 1))
    read -r blood blood_heap blood_sum < <(each $call "$calls" "$scratch/trial" cost)
    read -r host host_heap host_sum < <(each $call "$calls" "$rust")
    [ "$blood_sum" = "$host_sum" ] || { echo "$call read other bytes in Rust" >&2; exit 1; }
    echo "| $call | $blood | $host | $((host - blood)) | $blood_heap | $host_heap |"
done
