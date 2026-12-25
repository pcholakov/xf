#!/bin/bash
# Lets signals interrupt a store's calls to the system, except for syncs:
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   trial/interrupt.sh /tmp/xf-trial/trial DIR RECORDS
#
# `strace` makes many calls of one kind fail with EINTR, one kind after another. The store must not
# notice, and must end like one that nobody disturbed. A sync is not tried, since the store has to
# stop there (rule 2 in FAULTS.md). Nor are `stat` and `close`, which Linux does not interrupt on a
# local disk. DIR must not exist.
set -euo pipefail
program=$(realpath "$1") dir=$2 records=$3
mkdir "$dir"
"$program" crash "$dir/sound" "$dir/trace.sound" "$records" 1

# Each kind of call, the first that fails, and how many calls it is from there to the next. The
# system makes some calls before the program begins, and it does not expect a signal yet.
while read -r call first step; do
    rm -rf "$dir/store" "$dir/store-exports" "$dir/trace"
    strace -f -o "$dir/log" -e trace="$call" -e inject="$call:error=EINTR:when=$first+$step" \
        "$program" crash "$dir/store" "$dir/trace" "$records" 1 ||
        { echo "FAILED: $call. See $dir"; exit 1; }
    [ "$(tail -n 1 "$dir/trace")" = "$(tail -n 1 "$dir/trace.sound")" ] ||
        { echo "FAILED: other contents after $call. See $dir"; exit 1; }
    count=$(grep -c INJECTED "$dir/log") || { echo "FAILED: no $call was interrupted"; exit 1; }
    echo "$call: $count interrupted, the same contents"
done <<END
openat 20 3
read 20 3
pread64 5 3
write 5 3
pwrite64 5 3
flock 1 2
getdents64 1 2
unlink 5 3
rename 5 3
END
rm -r "$dir"
