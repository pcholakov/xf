#!/bin/bash
# Measures a disk without any engine, at growing queue depths. Needs `fio` and `jq`.
#
#   trial/disk.sh /mnt/disk
#
# Every line runs for SECONDS_EACH after a start of SECONDS_BEFORE that does not count, so that
# short bursts of cloud disks are spent. The default is about 20 minutes in all.
set -euo pipefail
[ $# = 1 ] || { echo "usage: disk.sh DIR" >&2; exit 2; }
size=${SIZE:-16G} seconds=${SECONDS_EACH:-30} before=${SECONDS_BEFORE:-15}
work=$(mktemp -d "$1/disk-trial.XXXXXX")
trap 'rm -rf "$work"' EXIT

# Prints one line of the table. The time is of a request, or of a sync where there are syncs.
measure() {
    local name=$1 at_once=$2
    shift 2
    fio --name=trial --time_based --runtime="$seconds" --ramp_time="$before" --size="$size" \
        --refill_buffers --group_reporting --output-format=json "$@" |
        jq -r --arg name "$name" --arg at_once "$at_once" '
            def ms: . / 1e4 | round / 100;
            .jobs[0] as $job
            | (if $job.read.io_bytes > 0 then $job.read else $job.write end) as $io
            | (if ($job.sync.total_ios // 0) > 0 then $job.sync.lat_ns else $io.clat_ns end) as $t
            | "| \($name) | \($at_once) | \($io.bw_bytes / 1e6 | round) | \($io.iops | round)" +
                " | \($t.percentile["50.000000"] | ms) | \($t.percentile["99.000000"] | ms) |"'
}

echo "| test | at once | MB/s | a second | ms, half within | ms, 99% |"
echo "|---|---|---|---|---|---|"
for depth in 1 2 4 8 16 32 64; do
    measure "read 16 KiB anywhere" $depth --filename="$work/reads" --rw=randread --bs=16k \
        --direct=1 --ioengine=libaio --iodepth=$depth
done
for depth in 1 4 16 64; do
    measure "read 256 KiB in order" $depth --filename="$work/reads" --rw=read --bs=256k \
        --direct=1 --ioengine=libaio --iodepth=$depth
done
rm "$work/reads"
for depth in 1 4 16 64; do
    measure "write 256 KiB in order" $depth --filename="$work/writes" --rw=write --bs=256k \
        --direct=1 --ioengine=libaio --iodepth=$depth
done
rm "$work/writes"
# As `xf` writes a table: through the page cache, then a sync.
for jobs in 1 2 4 8; do
    measure "write 8 MiB and sync" $jobs --directory="$work" --rw=write --bs=8M \
        --ioengine=sync --fsync=1 --numjobs=$jobs --size=1G
    rm "$work"/trial.*
done
measure "write 4 KiB and sync" 1 --filename="$work/small" --rw=write --bs=4k \
    --ioengine=sync --fsync=1 --size=1G
