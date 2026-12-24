#!/bin/bash
# Kills a store on LazyFS again and again, drops what it had not synced, and checks that it ends
# like a store that nobody disturbed. Every third life is that of a store made from its exports,
# which must end the same, and at last every export that was reported must be there. Runs in the
# container of lazyfs.Dockerfile:
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   docker build -t xf-lazyfs - < trial/lazyfs.Dockerfile
#   docker run --rm --device /dev/fuse --cap-add SYS_ADMIN --security-opt apparmor=unconfined \
#       -v /tmp/xf-trial:/program:ro -v "$PWD/trial/crash.sh:/crash.sh:ro" \
#       xf-lazyfs /crash.sh LIVES RECORDS SEED
#
# LazyFS loses the contents of files, but never their names. FAULTS.md says what covers those.
set -euo pipefail
lives=$1 records=$2 RANDOM=$3
work=/work
mkdir -p $work/mnt $work/root
touch $work/trace $work/trace.sound $work/trace.import

fail() {
    echo "FAILED: $1"
    tail -n 3 $work/trace
    exit 1
}

cat > $work/lazyfs.toml <<TOML
[faults]
fifo_path="$work/faults"
fifo_path_completed="$work/faults.done"
[cache]
apply_eviction=false
[cache.simple]
custom_size="1GB"
blocks_per_page=1
[filesystem]
log_all_operations=false
logfile="$work/lazyfs.log"
TOML
# With several threads of its own, LazyFS can deadlock when a store and its helper use it at once.
(cd /lazyfs/lazyfs &&
    ./scripts/mount-lazyfs.sh --single-thread -c $work/lazyfs.toml -m $work/mnt -r $work/root)
for _ in $(seq 50); do mountpoint -q $work/mnt && break; sleep 0.1; done
mountpoint -q $work/mnt || fail "LazyFS is not mounted"
# Held open all the time, because LazyFS opens it once.
exec 9<> $work/faults.done

/program/trial crash $work/sound $work/trace.sound "$records" 0 || fail "the undisturbed store"

roots() { grep '^root ' "$1" | sort -u; }

# Checks the store that was made from an export, and makes room for the next.
imported=0
check_import() {
    local others
    others=$(comm -23 <(roots $work/trace.import) <(roots $work/trace.sound))
    [ -z "$others" ] || fail "other roots after an import: $others"
    [ "$(tail -n 1 $work/trace.import)" = "$(tail -n 1 $work/trace.sound)" ] ||
        fail "other contents after an import"
    rm -r $work/mnt/import
    : > $work/trace.import
    imported=$((imported + 1))
}

# Sets the program of a life: of the store or of an import, and with a helper thread or without.
choose() {
    case $1 in
        store) program=(crash $work/mnt/store $work/trace "$records" "$2") ;;
        import) program=(crash-import $work/mnt/import $work/trace.import "$records" "$2"
            $work/mnt/store-exports $work/trace) ;;
    esac
}
killed=0 dropped=0
for life in $(seq "$lives"); do
    # Lives with a helper follow lives without one, and the other way round.
    if [ $((life % 3)) = 0 ]; then from=import; else from=store; fi
    choose $from $((RANDOM % 2))
    /program/trial "${program[@]}" &
    child=$!
    sleep "$((RANDOM % 2)).$(printf %03d $((RANDOM % 1000)))"
    if kill -9 $child 2>/dev/null; then killed=$((killed + 1)); fi
    status=0
    wait $child 2>/dev/null || status=$?
    # 137 is our own kill. Anything else but success is a failure of the store.
    [ $status = 137 ] || [ $status = 0 ] || fail "life $life ended with $status"
    if [ $status = 0 ] && [ -s $work/trace.import ] && [ $((life % 3)) = 0 ]; then
        check_import
    fi
    if [ $((life % 4)) != 0 ]; then
        echo "lazyfs::clear-cache" > $work/faults
        read -r -t 60 -u 9 _ || fail "LazyFS does not answer"
        dropped=$((dropped + 1))
    fi
done
choose store 1
/program/trial "${program[@]}" || fail "the last life"
choose import 1
/program/trial "${program[@]}" || fail "the last life after an import"
check_import
reported=$(/program/trial import-each $work/mnt/store-exports $work/trace $work/mnt/each) ||
    fail "an export that was reported"
diff <(roots $work/trace) <(roots $work/trace.sound) > /dev/null || fail "other roots"
[ "$(tail -n 1 $work/trace)" = "$(tail -n 1 $work/trace.sound)" ] || fail "other contents"
echo "$lives lives, $killed killed, cache dropped after $dropped: the same" \
    "$(roots $work/trace | wc -l) roots and the same contents"
echo "$imported stores made from exports: the same. All $reported exports reported are there"
