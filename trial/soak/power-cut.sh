#!/bin/bash
# Gives a replica a file system of its own, so that a power cut can be played to it alone.
#
#   IMAGE=FILE MOUNT=DIR power-cut.sh make GIB   makes and mounts it, for the user who calls this
#   IMAGE=FILE MOUNT=DIR power-cut.sh cut        drops all that it has not written to the image yet
#   IMAGE=FILE MOUNT=DIR power-cut.sh back       mounts it again, once nobody has files open there
#   IMAGE=FILE MOUNT=DIR power-cut.sh remove
#
# This finds a missing sync, because the kernel forgets what it did not write. The image keeps the
# order in which the kernel wrote: for a disk that changes the order, see `trial/block_log.blood`.
set -euo pipefail
: "${IMAGE:?}" "${MOUNT:?}"

mount_image() {
    # Without O_DIRECT, the image would go through the page cache a second time.
    local loop
    loop=$(sudo losetup --find --show --direct-io=on "$IMAGE")
    sudo mount -o noatime "$loop" "$MOUNT"
}

unmount_image() {
    local loop
    loop=$(findmnt -no SOURCE "$MOUNT")
    sudo umount "$MOUNT"
    sudo losetup --detach "$loop"
}

case ${1:-} in
    make)
        [ ! -e "$IMAGE" ] || { echo "$IMAGE is there already" >&2; exit 1; }
        truncate -s "$2G" "$IMAGE"
        mkfs.ext4 -q "$IMAGE"
        mkdir -p "$MOUNT"
        mount_image
        sudo chown "$(id -u)" "$MOUNT"
        ;;
    # Without -f, this does not even write the journal.
    cut) sudo xfs_io -x -c shutdown "$MOUNT" ;;
    back) unmount_image && mount_image ;;
    remove) unmount_image && rm "$IMAGE" ;;
    *) sed -n '2,7s/^# *//p' "$0" >&2; exit 2 ;;
esac
