#!/bin/bash
# Checks a store on what its disk held after every flush, had the power failed right then:
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   sudo trial/replay.sh /tmp/xf-trial/trial ext4 RECORDS SEED HELPER [import]
#
# The file system is `ext4`, `xfs` or `btrfs`. A store lives on it once, while dm-log-writes logs
# all that the disk gets, and what the store promises. Then the log is played flush by flush. After
# each, a copy of the disk is mounted, and the store in it must keep every promise made so far. So
# must another copy, which also has some of the writes that came next, chosen by SEED. If HELPER is
# 1, another thread makes the store's tables.
#
# With `import`, a store has exported half of the records before the log begins. What is logged is
# another store, made from the newest export, that applies the rest. Until its import is reported,
# there must be a store that is whole, or none and the import can start again.
#
# Needs root, and the kernel module `dm-log-writes`. Disks are files in /dev/shm, about 1 GB in all.
set -euo pipefail
program=$(realpath "$1") fs=$2 records=$3 seed=$4 helper=$5 import=${6:-}
size=400M
work=$(mktemp -d "/dev/shm/xf-replay-$fs.XXXXXX")
logged=xf-replay-$$ mnt=$work/mnt loops=()

case $fs in
    ext4) mkfs="mkfs.ext4 -q -E nodiscard" options=nodiscard ;;
    xfs) mkfs="mkfs.xfs -q -K" options=nodiscard ;;
    btrfs) mkfs="mkfs.btrfs -q -K" options=nodiscard ;;
    *) echo "no such file system: $fs"; exit 2 ;;
esac

attach() {
    # Tears are between sectors, and few disks tear 4 KiB.
    loop=$(losetup --find --show --sector-size 4096 "$1")
    loops+=("$loop")
}

detach() {
    losetup --detach "$loop"
    unset 'loops[-1]'
}

clean() {
    status=$?
    set +e
    [ -z "${marker:-}" ] || kill "$marker"
    mountpoint -q "$mnt" && umount "$mnt"
    dmsetup info "$logged" > /dev/null 2>&1 && dmsetup remove --retry "$logged"
    for loop in "${loops[@]}"; do losetup --detach "$loop"; done
    if [ $status = 0 ]; then rm -r "$work"; else echo "left in $work"; fi
}
trap clean EXIT

forget() { [ "$fs" != btrfs ] || btrfs device scan --forget; }

# Btrfs knows disks by an id that all copies share, so make sure that this is the right one.
mount_disk() {
    forget
    mount -t "$fs" -o "$options" "$1" "$mnt"
    [ "$(findmnt -n -o SOURCE "$mnt")" = "$1" ] || { echo "another disk is mounted"; exit 1; }
}

modprobe dm-log-writes
mkdir "$mnt" "$work/pipes"
mkfifo "$work/pipes/marks" "$work/pipes/marked"
touch "$work/trace" "$work/trace.live" "$work/trace.sound"
"$program" crash "$work/sound" "$work/trace.sound" "$records" 0

truncate -s $size "$work/disk"
truncate -s 8G "$work/log"
attach "$work/disk"; disk=$loop
$mkfs "$disk" > /dev/null
sync "$disk"
from=()
if [ "$import" = import ]; then
    mount_disk "$disk"
    "$program" crash "$mnt/first" "$work/trace.from" $((records / 2)) 0
    umount "$mnt"
    sync "$disk"
    from=("$mnt/first-exports" "$work/trace.from")
fi
cp --sparse=always "$work/disk" "$work/played"
attach "$work/log"
dmsetup create "$logged" --table \
    "0 $(blockdev --getsz "$disk") log-writes $disk $loop"

mount_disk "/dev/mapper/$logged"
while read -r line < "$work/pipes/marks"; do
    dmsetup message "$logged" 0 mark "${line// /:}"
    : > "$work/pipes/marked"
done &
marker=$!
"$program" crash-marked "$mnt/store" "$work/trace.live" "$records" "$helper" "$work/pipes" \
    "${from[@]}"
kill $marker
marker=
umount "$mnt"
dmsetup remove --retry "$logged"
detach
loop=$disk
detach

steps=0 torn=0 none=0

# Checks the disk in the file `copy`.
check() {
    attach "$work/copy"
    mount_disk "$loop"
    if ! found=$("$program" check-loss "$mnt/store" "$work/trace" "$work/trace.sound" \
        "$records" "$work/spare" "${from[@]}" 2>&1); then
        echo "FAILED $fs, $1: $found"
        tail -n 2 "$work/trace"
        exit 1
    fi
    case $found in "no store yet"*) none=$((none + 1)) ;; esac
    umount "$mnt"
    detach
}

while true; do
    entry=$("$program" log-step "$work/log" "$work/played" "$work/place" "$work/trace")
    [ "$entry" != end ] || break
    steps=$((steps + 1))
    cp --sparse=always "$work/played" "$work/copy"
    check "after entry $entry"
    cp --sparse=always "$work/played" "$work/copy"
    writes=$("$program" log-tear "$work/log" "$work/copy" "$work/place" $((seed + steps)))
    torn=$((torn + writes))
    check "after entry $entry, with some of the next $writes writes"
done
# All promises were in the log.
cmp <(grep -E '^(durable|exported) ' "$work/trace.live") "$work/trace"
echo "$fs: $steps flushes, $(wc -l < "$work/trace") promises, $torn writes torn," \
    "$none disks without a store yet; the last $found"
