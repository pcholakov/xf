#!/bin/bash
# Runs the soak at 1/64 of its size, and judges what it counts: see README.md.
#
#   small.sh [profile|cases|soak|all] [DIR]  in memory
#   small.sh disk DIR    on a disk, with little memory, and with power cuts for `b`
#
# `profile` takes about a minute, `cases` 3 and `soak` about 15. DIR must not exist, and needs 10
# GiB. It is deleted if all is well, and is kept otherwise. `cases` needs `strace`. Behind
# `bench-lock` if others measure on the machine.
#
# `disk` needs Docker and a systemd user session, but not root. MEMORY is what both replicas have,
# page cache included. LazyFS has 4 GiB more for what it may have to forget. It takes MINUTES, 40 by
# default, and then as long as both need to get to the same record. The limits are not judged, since
# it does not get as far.
set -euo pipefail
cd "$(dirname "$0")"
part=${1:-all} dir=${2:-/dev/shm/xf-small-soak}
[[ $part =~ ^(profile|cases|soak|all|disk)$ ]] || { sed -n '4,5p' "$0" >&2; exit 2; }
target_dir=${SOAK_TARGET_DIR:-target/small}
cargo build --release --features small --target-dir "$target_dir"
mkdir "$dir"
cp "$PWD/$target_dir/release/xf-soak" "$dir/xf-soak"
soak=$dir/xf-soak
trap '[ $? = 0 ] || echo "everything is in $dir" >&2' EXIT

# As fast as it can. The minutes are only for a machine that is far too slow.
run() {
    "$@" "$soak" run a="$dir/a" b="$dir/b/store" state="$dir/state" export="$dir/export" \
        judge=1 long_minutes=600 rate=1000000 hurry=40 export_minutes=5 "${more[@]}" ||
        { cat "$dir/state/FAILED" >&2; exit 1; }
    cat "$dir/state/PASSED"
    echo
}

if [ "$part" = profile ] || [ "$part" = all ]; then
    "$soak" profile dir="$dir/profile"
    rm -r "$dir/profile"
fi
if [ "$part" = cases ] || [ "$part" = all ]; then
    # Others each time. If one fails, this says how to run it again.
    "$soak" cases dir="$dir/cases" seed="$(date +%s)" seconds=180 jobs=4
fi
if [ "$part" = soak ] || [ "$part" = all ]; then
    mkdir "$dir/b"
    more=(minutes=60)
    run env
fi
if [ "$part" = disk ]; then
    export ROOT=$dir/b.root MOUNT=$dir/b
    unit=xf-soak-$$
    ./lazyfs.sh make
    end() {
        systemctl --user stop "$unit.scope" 2> /dev/null || true
        ./lazyfs.sh remove
        echo "everything is in $dir" >&2
    }
    trap end EXIT
    # Such small tables need many syncs, so the disk decides how fast this goes. `rate` keeps `b`,
    # whose syncs cost less, from running far ahead of `a`.
    more=(judge=0 minutes="${MINUTES:-40}" fill=0 rate="${RATE:-80}" cut="$PWD/lazyfs.sh")
    run systemd-run --user --scope --quiet --unit="$unit" \
        -p MemoryMax="${MEMORY:-256M}" -p MemorySwapMax=0
    echo "$(grep -c "then PowerCut" "$dir/state/log") lives of b were to end with a power cut"
    trap - EXIT
    ./lazyfs.sh remove
    sleep 1
fi
rm -r "$dir"
