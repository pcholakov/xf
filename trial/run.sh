#!/bin/bash
# Runs a program with a limit on its memory, and prints how it used the disk and the CPU. The limit
# includes Linux's page cache, so reads of a store larger than MEMORY reach the disk.
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   /tmp/xf-trial/trial workload 8192 |
#       trial/run.sh 1G /mnt/disk /tmp/xf-trial/trial measure /mnt/disk/xf
#
# ON is any directory on the disk to watch. The disk's figures include everybody who uses it, so
# keep it idle otherwise. Needs a systemd user session.
#
# Linux does not count every wait as one for a disk: waits for a commit of ext4's journal, which
# every sync needs, are missing. `trial measure` has one thread, so it waited for all the time that
# it did not compute.
set -euo pipefail

if [ "${1:-}" != --inside ]; then
    [ $# -ge 3 ] || { echo "usage: run.sh MEMORY ON PROGRAM ARGUMENTS..." >&2; exit 2; }
    memory=$1
    shift
    exec systemd-run --user --scope --quiet -p MemoryMax="$memory" -p MemorySwapMax=0 \
        "$0" --inside "$memory" "$@"
fi

memory=$2 on=$3
shift 3
disk=$(basename "$(realpath "$(findmnt -no SOURCE -T "$on")")")
group=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)

# Milliseconds since boot; sectors of 512 bytes read and written; requests read and written;
# milliseconds busy; milliseconds that requests spent in the disk's queue, summed; microseconds that
# the program waited for a disk, and that it computed.
sample() {
    awk '{ printf "%d ", $1 * 1000 }' /proc/uptime
    awk '{ printf "%s %s %s %s %s %s ", $3, $7, $1, $5, $10, $11 }' "/sys/class/block/$disk/stat"
    awk '/^some/ { sub("total=", "", $5); printf "%s ", $5 }' "$group/io.pressure"
    awk '/^usage_usec/ { print $2 }' "$group/cpu.stat"
}

before=$(sample)
status=0
"$@" || status=$?
echo "$before $(sample) $memory $disk $(cat "$group/memory.peak")" | awk '{
    for (i = 1; i <= 9; i++) d[i] = $(i + 9) - $i
    seconds = d[1] / 1000
    requests = d[4] + d[5]
    print "\n| | |\n|---|---|"
    printf "| memory limit, and most used | %s, %d MiB |\n", $19, $21 / 1048576
    printf "| time | %.1f s |\n", seconds
    printf "| of that, counted by Linux as waiting for a disk | %.1f s |\n", d[8] / 1e6
    printf "| CPU time, all threads | %.1f s |\n", d[9] / 1e6
    printf "| `%s`: read, written | %d, %d MiB |\n", $20, d[2] / 2048, d[3] / 2048
    printf "| speed, both ways | %.0f MB/s |\n", (d[2] + d[3]) * 512 / 1e6 / seconds
    printf "| requests | %.0f a second, %.0f KiB each |\n", requests / seconds, \
        (d[2] + d[3]) / 2 / (requests ? requests : 1)
    printf "| busy | %.0f%% of the time |\n", d[6] / d[1] * 100
    printf "| queue depth while busy | %.1f |\n", d[7] / (d[6] ? d[6] : 1)
}'
exit $status
