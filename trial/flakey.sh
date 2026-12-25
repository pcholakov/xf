#!/bin/bash
# Checks a store on a real file system whose disk fails its writes now and then:
#
#   cargo build --release                                      # in trial/soak
#   sudo trial/flakey.sh trial/soak/target/release/xf-soak ext4 ROUNDS SEED
#
# The file system is `ext4`, `xfs` or `btrfs`. In each round a store, mostly with a helper, applies
# records and checks what it reads, until dm-flakey fails every write for a while, long or short. If
# a sync fails, the store must stop. If none does, it goes on until it is killed. Then the disk
# works again, and the next round opens the store. Sometimes that sees what the kernel still has in
# memory but never wrote, and sometimes only what is on the disk. Either way all that the store
# called durable must be there. At the end, every pair is compared with what should be there.
#
# The journal of ext4 and XFS is on a disk of its own, which does not fail. Otherwise the file
# system mostly stops for good, and the store never meets a disk that works again.
#
# Needs root, the kernel module `dm-flakey`, `xfs_io`, and 4 GB in /dev/shm.
set -euo pipefail
program=$(realpath "$1") fs=$2 rounds=$3
RANDOM=$4
work=$(mktemp -d "/dev/shm/xf-flakey-$fs.XXXXXX")
name=xf-flakey-$$ mnt=$work/mnt state=$work/state life='' loop='' journal=''

clean() {
    status=$?
    set +e
    [ -z "$life" ] || kill -9 "$life"
    dmsetup info "$name" > /dev/null 2>&1 && works
    mountpoint -q "$mnt" && umount "$mnt"
    dmsetup info "$name" > /dev/null 2>&1 && dmsetup remove --retry "$name"
    [ -z "$loop" ] || losetup --detach "$loop"
    [ -z "$journal" ] || losetup --detach "$journal"
    if [ $status = 0 ]; then rm -r "$work"; else echo "left in $work"; fi
}
trap clean EXIT

# Without flushing first, and without asking the file system to.
become() {
    dmsetup suspend --noflush --nolockfs "$name"
    dmsetup load "$name" --table "$1"
    dmsetup resume "$name"
}
works() { become "0 $sectors linear $loop 0"; }
fails() { become "0 $sectors flakey $loop 0 0 3600 1 error_writes"; }

remount() {
    # The kernel must forget what it did not write, not write it now. Btrfs cannot be told to, but
    # it takes no more writes after one that failed for its own data.
    xfs_io -x -c shutdown "$mnt" 2> /dev/null || true
    umount "$mnt"
    mount -t "$fs" -o "$options" "/dev/mapper/$name" "$mnt"
}

mkdir "$mnt" "$state"
truncate -s 4G "$work/disk"
loop=$(losetup --find --show "$work/disk")
sectors=$(blockdev --getsz "$loop")
modprobe dm-flakey
dmsetup create "$name" --table "0 $sectors linear $loop 0"
truncate -s 256M "$work/journal"
journal=$(losetup --find --show "$work/journal")
options=noatime
case $fs in
    ext4)
        mkfs.ext4 -q -b 4096 -O journal_dev "$journal"
        mkfs.ext4 -q -b 4096 -J device="$journal" "/dev/mapper/$name"
        ;;
    xfs)
        mkfs.xfs -q -l logdev="$journal" "/dev/mapper/$name"
        options=noatime,logdev=$journal
        ;;
    btrfs) mkfs.btrfs -q "/dev/mapper/$name" ;;
    *) echo "no such file system: $fs"; exit 2 ;;
esac
mount -t "$fs" -o "$options" "/dev/mapper/$name" "$mnt"
# The end of its input asks a store to stop, so this keeps it open.
mkfifo "$work/input"
exec 3<> "$work/input"

# Becomes the store's process, so call it in a shell of its own.
run() {
    exec "$program" life name=a dir="$mnt/store" state="$state" disk_fails=1 fill=1000000000 "$@"
}

stopped=0 unhurt=0 kept=0
for ((round = 1; round <= rounds; round++)); do
    run seed=$round helper=$((RANDOM % 4 > 0)) transactions=$((RANDOM % 2)) \
        <&3 >> "$work/out" 2>&1 &
    life=$!
    sleep "$((RANDOM % 3)).$((RANDOM % 10))"
    fails
    if [ $((RANDOM % 2)) = 0 ]; then
        sleep "$(printf '0.%03d' $((RANDOM % 100)))"
        works
    fi
    status=0
    timeout 5 tail --pid="$life" -f /dev/null || { kill -9 "$life"; }
    wait "$life" || status=$?
    life=
    works
    case $status in
        5) stopped=$((stopped + 1)) ;;
        137) unhurt=$((unhurt + 1)) ;;
        *)
            echo "FAILED $fs, round $round, status $status"
            cat "$state/FAILED" || tail -n 3 "$work/out"
            exit 1
            ;;
    esac
    # A file system may have stopped as well. If not, the store can meet what was never written.
    if [ $((RANDOM % 2)) = 0 ] && touch "$mnt/probe" 2> /dev/null && sync "$mnt/probe" 2> /dev/null
    then
        kept=$((kept + 1))
    else
        remount
    fi
done
remount
last=$((10#$(cat "$state/reserved-a") + 1))
(run until=$last verify=1 <&3 >> "$work/out" 2>&1) ||
    { echo "FAILED $fs, at the end"; cat "$state/FAILED" || tail -n 3 "$work/out"; exit 1; }
# A root that was defined twice must have come out the same.
twice=$(grep '^root ' "$work/out" | sort -u | cut -d' ' -f2 | uniq -d)
[ -z "$twice" ] || { echo "FAILED $fs: two roots at $twice"; exit 1; }
echo "$fs: $rounds rounds, $stopped stopped by the disk, $unhurt unhurt," \
    "$kept opened again without mounting; $(grep ^verified "$work/out")"
