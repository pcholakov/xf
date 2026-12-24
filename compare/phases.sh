#!/bin/bash
# Says where `xf` spends its time, on the workload of `ledger.sh`: the processor's by phase of
# applying a record, and the time that system calls took. The engine has no clock of its own.
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   compare/phases.sh XF_COMPARE /tmp/xf-trial/trial /mnt/nvme/xf-phases
#
# Run it on perf-box, through `trial/bench-lock`. Needs `perf` and sudo. Leave the program's debug
# information in, or functions that were put into their callers have no names. A wait for a lock is
# `futex`. Both tables cover the whole run, also the filling before the steady phase.
set -euo pipefail

[ $# = 3 ] || { echo "usage: phases.sh XF_COMPARE TRIAL DIR" >&2; exit 2; }
here=$(dirname "$(realpath "$0")")
program=$(realpath "$1") trial=$(realpath "$2") dir=$3
settings=(records=1000000 batch=2 retained=100000)

mkdir -p "$dir"
trap 'sudo rm -rf "$dir/store" "$dir/samples" "$dir/script"' EXIT
run() {
    rm -rf "$dir/store"
    sync
    "$here/../trial/run.sh" 1G "$dir" sudo "$@" -- \
        sudo -u "$USER" "$program" xf "$dir/store" "${settings[@]}" > /dev/null
}

run perf record --quiet -F 199 --call-graph dwarf,16384 -o "$dir/samples"
sudo perf script -i "$dir/samples" -F comm,ip,sym 2> /dev/null > "$dir/script"
"$trial" phases "$dir/script"

run perf trace --summary --output "$dir/calls"
echo
# Every process that it saw has a part. The program's own threads are the ones that matter.
name=$(basename "$program")
sudo awk -v name="${name:0:15}" '
    / events, / { is_program = $1 == name }
    is_program && (/ events, / || /syscall/ || /msec/ || $4 >= 1) { print }' "$dir/calls"
sudo rm "$dir/calls"
