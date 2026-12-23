#!/bin/bash
# Exports a store while it takes records, then imports an export in a new process, replays the rest
# and compares the last root. WORKLOAD is a file: see workload.blood.
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   /tmp/xf-trial/trial workload 4096 > /tmp/xf-trial/workload
#   trial/export.sh /tmp/xf-trial/trial /tmp/xf-trial/workload DIR MIB
#
# DIR must not exist. It gets the store, its exports and the copy.
set -euo pipefail
trial=$1 workload=$2 dir=$3 interval=$4
mkdir "$dir"
"$trial" export "$dir/store" "$dir/exports" "$interval" < "$workload" | tee "$dir/exported"
root=$(sed -n 's/^root //p' "$dir/exported")
"$trial" import "$dir/exports" "$dir/copy" "$root" < "$workload"
