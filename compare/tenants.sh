#!/bin/bash
# Measures what a store for each tenant costs: the same load, spread over more and more stores.
#
#   compare/tenants.sh XF_COMPARE /mnt/disk/tenants RESULTS [PATTERN]
#
# With PATTERN, only the runs whose names match it. Needs bpftrace and sudo, to count syncs.
set -euo pipefail

[ $# -ge 3 ] || { echo "usage: tenants.sh XF_COMPARE DIR RESULTS [PATTERN]" >&2; exit 2; }
program=$1 dir=$2 results=$3 pattern=${4:-.}
here=$(dirname "$(realpath "$0")")
mkdir -p "$dir" "$results"
name15=$(basename "$program" | cut -c1-15)

# Syncs of the program in each second, also of its threads. NAME.syncs has a line for each second.
count_syncs() {
    sudo bpftrace -e "
        tracepoint:syscalls:sys_enter_fsync, tracepoint:syscalls:sys_enter_fdatasync
        / strncmp(curtask->group_leader->comm, \"$name15\", 15) == 0 / { @ = count(); }
        interval:s:1 { print(@); clear(@); }" > "$1" 2> "$1.errors"
}

run() {
    local name=$1 engine=$2
    shift 2
    [[ $name =~ $pattern ]] || return 0
    [ ! -e "$results/$name.md" ] || return 0 # So that it can go on where it stopped.
    rm -rf "$dir/store"
    sync
    count_syncs "$results/$name.syncs" &
    sleep 2
    "$here/../trial/run.sh" 1G "$dir" "$program" "$engine" "$dir/store" retained=200000 \
        "timeline=$results/$name.csv" "$@" > "$results/$name.part" 2>&1 || echo "failed: $name"
    sudo pkill -INT -f "^bpftrace .*$name15" || true
    wait
    # How many files there are of each size, in powers of two.
    find "$dir/store" -type f -printf '%s\n' | awk '
        { for (n = 1; n < $1; n *= 2) {} count[n]++; sum[n] += $1 }
        END { for (n in count) print n, count[n], sum[n] }' | sort -n > "$results/$name.sizes"
    mv "$results/$name.part" "$results/$name.md"
    rm -rf "$dir/store"
}

# As fast as it can, and then records that arrive at a pace that one store keeps up with.
for work in "typical batch=2 records=400000" "paced batch=32 rate=1000 records=100000"; do
    read -r name settings <<< "$work"
    # shellcheck disable=SC2086 # The settings are words.
    {
        run "$name-xf" xf $settings
        for tenants in 1 20 60 200; do
            run "$name-$tenants" group "tenants=$tenants" $settings
        done
        # One tenant with most of the data, tables that are larger, and no share of the limits.
        run "$name-60-skewed" group tenants=60 skew=80 $settings
        for tenants in 20 60 200; do
            run "$name-$tenants-2mib" group "tenants=$tenants" table_kib=2048 $settings
        done
        run "$name-60-preset" group tenants=60 scaled=0 $settings
        # One tenant is suddenly four fifths of the load: in one store, in a store whose limits
        # still follow from its old share, and with the whole preset for every store.
        run "$name-xf-burst" xf tenants=60 burst=80 $settings
        run "$name-60-burst" group tenants=60 burst=80 $settings
        run "$name-60-preset-burst" group tenants=60 burst=80 scaled=0 $settings
        # One cycle for all stores.
        for tenants in 1 200 1000; do
            run "$name-$tenants-together" together "tenants=$tenants" table_kib=2048 $settings
        done
        run "$name-60-together" together tenants=60 table_kib=2048 $settings
        run "$name-60-together-burst" together tenants=60 burst=80 table_kib=2048 $settings
    }
done
