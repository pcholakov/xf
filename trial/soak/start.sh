#!/bin/bash
# Starts the soak as a system service on the machine it is run on, behind `bench-lock`.
#
#   start.sh WHO MINUTES ROOT STATE [name=value...]
#
# ROOT is a directory on the disk under test, and STATE one on another disk. Both must be new. The
# service has 16 GiB of memory, page cache included, so most reads of the data go to the disk.
# `journalctl -u xf-soak` and STATE say what happens. `systemctl stop xf-soak` ends it.
set -euo pipefail
[ $# -ge 4 ] || { sed -n '4p' "$0" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
who=$1 minutes=$2 root=$3 state=$4
shift 4
mkdir "$root" "$state"
export IMAGE=$root/b.img MOUNT=$root/b
"$here/power-cut.sh" make 1000
sudo systemd-run --unit=xf-soak --uid="$(id -u)" --gid="$(id -g)" \
    -p MemoryMax="${MEMORY:-16G}" -p LimitNOFILE=65536 -p LimitCORE=infinity \
    -p WorkingDirectory="$state" -E HOME="$HOME" -E IMAGE="$IMAGE" -E MOUNT="$MOUNT" \
    /usr/local/bin/bench-lock run "$who" "a soak of $minutes minutes" \
    "$here/xf-soak" run a="$root/a" b="$MOUNT/store" state="$state" minutes="$minutes" \
    cut="$here/power-cut.sh" export="$root/export" "$@"
