#!/bin/bash
# Lets several processes fight over one store, and kills some of them with SIGKILL:
#
#   blood build xf.trial.main -o /tmp/xf-trial/trial
#   trial/race.sh /tmp/xf-trial/trial DIR ROUNDS RECORDS SEED
#
# Each round starts with no store, and with three processes that all want to make it. Whenever one
# is killed, another takes its place at once. Only one may have the store at a time, whoever opens
# it must see all that was durable, and the last contents must be those of a store that nobody
# fought over. DIR must not exist, and belongs on the file system to check.
set -euo pipefail
program=$(realpath "$1") dir=$2 rounds=$3 records=$4
RANDOM=$5
mkdir "$dir"
declare -A pids=()
trap 'kill -9 "${pids[@]}" 2> /dev/null || true' EXIT

"$program" crash "$dir/sound" "$dir/trace.sound" "$records" 0
sound=$(tail -n 1 "$dir/trace.sound")

fail() {
    echo "FAILED in round $round: $1. See $dir"
    exit 1
}

started=0
start() {
    started=$((started + 1))
    "$program" race "$dir/store" "$dir/trace" "$records" "p$started" $((RANDOM * 32768 + RANDOM)) \
        >> "$dir/refused" 2>> "$dir/errors" &
    pids[$1]=$!
}

killed=0
for ((round = 1; round <= rounds; round++)); do
    rm -rf "$dir/store"
    : > "$dir/trace"
    : > "$dir/errors"
    for slot in 1 2 3; do start $slot; done
    # The first kills come while the store is being made.
    for ((i = RANDOM % 12; i > 0; i--)); do
        sleep "0.0$((RANDOM % 5))$((RANDOM % 10))"
        slot=$((RANDOM % 3 + 1)) status=0
        kill -9 "${pids[$slot]}" 2> /dev/null || true
        wait "${pids[$slot]}" 2> /dev/null || status=$?
        [ $status = 137 ] || [ $status = 0 ] || fail "$(cat "$dir/errors")"
        [ $status = 0 ] || killed=$((killed + 1))
        start $slot
    done
    for slot in 1 2 3; do
        timeout 120 tail --pid="${pids[$slot]}" -f /dev/null || fail "nobody gets the store"
        wait "${pids[$slot]}" || fail "$(cat "$dir/errors")"
    done
    # After a killed process, the next one begins without a word that the first one left.
    awk '$2 == "holds" { if (holder != "") cut++; holder = $1; next }
        $1 != holder { print "line " NR ": " $1 " while " holder " has the store"; exit 1 }
        $2 == "leaves" { holder = "" }
        END { print cut + 0 }' "$dir/trace" > "$dir/verdict" || fail "$(head -n 1 "$dir/verdict")"
    cat "$dir/verdict" >> "$dir/cut"
    grep -c ' holds ' "$dir/trace" >> "$dir/holds"
    [ "$(awk '$2 == "contents" { print $2, $3 }' "$dir/trace" | sort -u)" = "$sound" ] ||
        fail "other contents"
done
sum() { awk '{ n += $1 } END { print n + 0 }' "$1"; }
echo "$rounds rounds: the store changed hands $(sum "$dir/holds") times, never had two holders," \
    "and refused $(sum "$dir/refused") times. $killed processes killed, $(sum "$dir/cut") of them" \
    "while they had the store"
trap - EXIT
rm -r "$dir"
