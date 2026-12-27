#!/bin/bash
# Plays power cuts to a replica like `power-cut.sh`, but with LazyFS and so without root:
#
#   ROOT=DIR MOUNT=DIR lazyfs.sh make     mounts it, with its files in ROOT; needs Docker once
#   ROOT=DIR MOUNT=DIR lazyfs.sh cut      nothing yet: the replica is only stopped
#   ROOT=DIR MOUNT=DIR lazyfs.sh back     once it is dead, drops all that it had not synced
#   ROOT=DIR MOUNT=DIR lazyfs.sh remove
#
# LazyFS loses the contents of files, but never their names. FAULTS.md says what covers those.
set -euo pipefail
: "${ROOT:?}" "${MOUNT:?}"
here=$(cd "$(dirname "$0")" && pwd)
program=$here/target/lazyfs

# Takes the program and its libraries out of the container, whose Linux need not be ours.
fetch() {
    local image=xf-lazyfs
    docker build -q -t $image - < "$here/../lazyfs.Dockerfile" > /dev/null
    mkdir -p "$program.new"
    docker run --rm $image bash -c 'cd /tmp && mkdir l && cp /lazyfs/lazyfs/build/lazyfs l &&
        cp $(ldd l/lazyfs | grep -o "/[^ ]*") l && tar -c -C l .' | tar -x -C "$program.new"
    mv "$program.new" "$program"
}

case ${1:-} in
    make)
        [ -d "$program" ] || fetch
        mkdir -p "$ROOT" "$MOUNT"
        cat > "$ROOT.toml" <<TOML
[faults]
fifo_path="$ROOT.faults"
fifo_path_completed="$ROOT.done"
[cache]
apply_eviction=false
[cache.simple]
custom_size="${CACHE:-4gb}"
blocks_per_page=1
[filesystem]
log_all_operations=false
logfile="$ROOT.log"
TOML
        # With several threads of its own it can deadlock.
        "$program/ld-linux-x86-64.so.2" --library-path "$program" "$program/lazyfs" "$MOUNT" \
            --config-path "$ROOT.toml" -o modules=subdir -o subdir="$ROOT" -s \
            > "$ROOT.out" 2>&1 < /dev/null
        for _ in $(seq 100); do
            if mountpoint -q "$MOUNT" && [ -p "$ROOT.done" ]; then exit; fi
            sleep 0.1
        done
        cat "$ROOT.out" >&2
        exit 1
        ;;
    cut) ;;
    back)
        exec 9<> "$ROOT.done"
        echo "lazyfs::clear-cache" > "$ROOT.faults"
        read -r -t 60 -u 9 _ || { echo "LazyFS does not answer" >&2; exit 1; }
        ;;
    remove) fusermount3 -u "$MOUNT" ;;
    *) sed -n '2,7s/^# *//p' "$0" >&2; exit 2 ;;
esac
