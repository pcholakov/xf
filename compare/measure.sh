#!/bin/bash
# Runs the whole comparison on one disk, one run at a time, and keeps what each one printed.
#
#   compare/measure.sh XF_COMPARE /mnt/disk/compare RESULTS [PATTERN]
#
# With PATTERN, only the runs whose names match it: '(xf|rocksdb)$' leaves out variants of RocksDB.
# The store is larger than the memory limit, so that reads reach the disk.
set -euo pipefail

[ $# -ge 3 ] || { echo "usage: measure.sh XF_COMPARE DIR RESULTS [PATTERN]" >&2; exit 2; }
program=$1 dir=$2 results=$3 pattern=${4:-.}
here=$(dirname "$(realpath "$0")")
mkdir -p "$dir" "$results"

run() {
    local name=$1 engine=$2
    shift 2
    [[ $name =~ $pattern ]] || return 0
    [ ! -e "$results/$name.md" ] || return 0 # So that it can go on where it stopped.
    rm -rf "$dir/store"
    sync
    local extra=("statistics=$results/$name.txt")
    [ "$engine" != xf ] || extra=(helper=1)
    "$here/../trial/run.sh" 1G "$dir" "$program" "$engine" "$dir/store" retained=200000 \
        "timeline=$results/$name.csv" "${extra[@]}" "$@" > "$results/$name.part" 2>&1
    mv "$results/$name.part" "$results/$name.md"
    rm -rf "$dir/store"
}

# A typical leader, a busy one, a follower, and records that arrive at a steady pace: one that both
# engines keep up with, and a faster one. `hard` data does not compress, as if it were encrypted.
for work in "typical batch=2" "busy batch=8" "follower batch=128" "paced batch=32 rate=4000" \
    "slow-paced batch=32 rate=1000 records=100000" "hard batch=2 random=100" \
    "hard-slow-paced batch=32 rate=1000 records=100000 random=100"; do
    read -r name settings <<< "$work"
    # shellcheck disable=SC2086 # The settings are words.
    {
        run "$name-xf" xf records=400000 $settings
        run "$name-rocksdb" rocksdb records=400000 $settings
        run "$name-rocksdb-128mib" rocksdb records=400000 memory=128 $settings
    }
done

# Long enough to replace every request that the store keeps, about 5,000,000 records, and then some.
# The runs above end long before a store of either engine has settled down.
for work in "long batch=2" "long-hard batch=2 random=100"; do
    read -r name settings <<< "$work"
    # shellcheck disable=SC2086 # The settings are words.
    {
        run "$name-xf" xf records=8000000 $settings
        run "$name-rocksdb" rocksdb records=8000000 $settings
    }
done
