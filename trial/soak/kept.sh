#!/bin/bash
# Starts full-size soaks from a store that is filled once and then kept.
#
#   kept.sh fill KEPT [RECORDS]           by default 4 million, which takes 22 GB
#   kept.sh check KEPT                    compares all of its data with the model
#   kept.sh run KEPT DIR [name=value...]  the soak, with clones of it as both replicas
#
# `fill` goes on where it was if it is stopped, or if RECORDS is raised. `run` needs DIR on the disk
# of KEPT, and deletes it if all is well. It takes MINUTES, 30 by default, and then nearly as long
# for both to get to the same record and be compared. MEMORY is 16G by default, page cache included.
# Each replica can come to take twice as much space as KEPT.
#
# A store never changes a table that it has written. So the tables of a clone are hard links, which
# take no space, and the kept ones are read-only. The other files are copied.
#
# KEPT belongs to one manifest format and one `model.rs`, which decides what every record writes.
# With others, `run` refuses it: fill a new one. Its settings stay those of the preset that it was
# filled with.
set -euo pipefail
[ $# -ge 2 ] && [[ $1 =~ ^(fill|check|run)$ ]] || { sed -n '4,6p' "$0" >&2; exit 2; }
part=$1 kept=$(realpath -m "$2")
shift 2
cd "$(dirname "$0")"
stamp=$(cat <(grep 'const MANIFEST_MAGIC' ../../engine/manifest.blood) src/model.rs | sha256sum)
cargo build --release
soak=$PWD/target/release/xf-soak

is_ours() {
    [ "$(cat "$kept/stamp")" = "$stamp" ] && return
    echo "$kept is of another format or model: fill a new one" >&2
    exit 1
}
# The end of its input would ask it to end.
exec 8<> <(:)
alone() {
    "$soak" life name=kept dir="$kept/store" state="$kept/state" profile=1 close=1 "$@" \
        <&8
    [ ! -e "$kept/state/FAILED" ]
}
clone() {
    mkdir -p "$1"
    find "$kept/store" -name '*.table' -exec ln -t "$1" {} +
    find "$kept/store" -maxdepth 1 -type f ! -name '*.table' -exec cp -t "$1" {} +
}

case $part in
    fill)
        if [ ! -e "$kept/stamp" ]; then
            mkdir -p "$kept/state"
            echo "$stamp" > "$kept/stamp"
        fi
        is_ours
        rm -f "$kept/records"
        SECONDS=0
        alone until="${1:-4000000}" > "$kept/output"
        chmod a-w "$kept"/store/*.table
        echo $((10#$(cat "$kept/state/durable-kept"))) > "$kept/records"
        echo "$(cat "$kept/records") records, $(du -sh "$kept/store" | cut -f1), $SECONDS s"
        ;;
    check)
        is_ours
        # In a clone, since opening a store changes it.
        clone "$kept.check"
        trap 'rm -r "$kept.check" "$kept.check-state"' EXIT
        cp -r "$kept/state" "$kept.check-state"
        until=$(tail -n 1 "$kept/state/reserved-kept")
        "$soak" life name=kept dir="$kept.check" state="$kept.check-state" until="$((10#$until))" \
            verify=1 <&8 | grep -E '^(opened|verified|closed)'
        ;;
    run)
        is_ours
        [ -e "$kept/records" ] || { echo "$kept is not full yet" >&2; exit 1; }
        dir=$(realpath -m "$1")
        shift
        mkdir "$dir" "$dir/state"
        free=$(df --output=avail "$dir" | tail -n 1) size=$(du -s "$kept/store" | cut -f1)
        [ "$free" -gt $((size * 4)) ] || { echo "the disk has too little space" >&2; exit 1; }
        trap '[ $? = 0 ] || echo "everything is in $dir" >&2' EXIT
        for name in a b; do
            clone "$dir/$name"
            for what in durable reserved; do
                cp "$kept/state/$what-kept" "$dir/state/$what-$name"
            done
        done
        systemd-run --user --scope --quiet -p MemoryMax="${MEMORY:-16G}" -p MemorySwapMax=0 \
            "$soak" run a="$dir/a" b="$dir/b" state="$dir/state" export="$dir/export" \
            minutes="${MINUTES:-30}" long_minutes=600 hurry=10 export_minutes=10 "$@" ||
            { cat "$dir/state/FAILED" >&2; exit 1; }
        cat "$dir/state/PASSED"
        echo
        rm -r "$dir"
        ;;
esac
