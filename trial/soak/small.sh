#!/bin/bash
# Runs the soak at 1/64 of its size, in memory, and judges what it counts: see README.md.
#
#   small.sh [profile|soak|all] [DIR]
#
# `profile` takes about a minute, and `soak` about 15. DIR must not exist, and needs 10 GiB. It is
# deleted if all is well, and is kept otherwise. Behind `bench-lock` if others measure on the
# machine.
set -euo pipefail
cd "$(dirname "$0")"
part=${1:-all} dir=${2:-/dev/shm/xf-small-soak}
[[ $part =~ ^(profile|soak|all)$ ]] || { sed -n '4p' "$0" >&2; exit 2; }
cargo build --release --features small --target-dir target/small
soak=$PWD/target/small/release/xf-soak
mkdir "$dir"
trap '[ $? = 0 ] || echo "everything is in $dir" >&2' EXIT
if [ "$part" != soak ]; then
    "$soak" profile dir="$dir/profile"
    rm -r "$dir/profile"
fi
if [ "$part" != profile ]; then
    # As fast as it can. An hour is only for a machine that is far too slow.
    "$soak" run a="$dir/a" b="$dir/b" state="$dir/state" export="$dir/export" \
        judge=1 minutes=60 long_minutes=600 rate=1000000 hurry=40 export_minutes=5 ||
        { cat "$dir/state/FAILED" >&2; exit 1; }
    cat "$dir/state/PASSED"
    echo
fi
rm -r "$dir"
