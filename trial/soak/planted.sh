#!/bin/bash
# Shows that the small soak notices what it is for. Runs parts of it on copies of the repository, up
# to four at once, with one of the faults in planted/ in each. Each must fail at the limit that is
# named here, and only there.
#
#   planted.sh [profile|soak|all] [DIR]
#
# DIR must not exist, and needs 30 GiB. `profile` takes 2 minutes with 16 CPUs, and `soak` 20 to 30.
# Changes that are not committed are left out.
set -euo pipefail
cd "$(dirname "$0")"
part=${1:-all} dir=${2:-/dev/shm/xf-planted}
[[ $part =~ ^(profile|soak|all)$ ]] || { sed -n '6p' "$0" >&2; exit 2; }
root=$(git rev-parse --show-toplevel)
mkdir "$dir"
declare -A limit=(
    [profile-heap]="bytes kept in Rust"
    [profile-kept]="bytes live in Blood"
    [profile-checkpoints]="bytes allocated in Blood"
    [soak-files]="(files at|tables on disk)"
    [soak-heap]="heap at"
    [soak-slabs]="KiB that slabs hold"
    [soak-checkpoints]="bytes that a checkpoint"
)
status=0
run_all() {
    local name failed names=()
    for name in "${!limit[@]}"; do [[ $name != "$1"-* ]] || names+=("$name"); done
    for name in "${names[@]}"; do
        git clone -q "$root" "$dir/$name"
        git -C "$dir/$name" apply "$PWD/planted/${name#*-}.patch"
        "$dir/$name/trial/soak/small.sh" "$1" "$dir/$name.out" > "$dir/$name.log" 2>&1 &
    done
    wait
    for name in "${names[@]}"; do
        # What went wrong, one to a line. The soak puts the time and the name in front.
        failed=$dir/$name.out/state/FAILED
        [ "$1" = soak ] || failed=$dir/$name.out/profile/FAILED
        if [ -f "$failed" ] &&
            sed 's/^[0-9]* [a-z]*: //; s/; /\n/g' "$failed" > "$dir/$name.wrong" &&
            ! grep -Eqv "^${limit[$name]}" "$dir/$name.wrong"; then
            echo "caught: $name"
            sed 's/^/    /' "$dir/$name.wrong"
            rm -r "$dir/$name" "$dir/$name.out"
        else
            echo "NOT caught as it should be: $name, see $dir/$name.log" >&2
            status=1
        fi
    done
}
[ "$part" = soak ] || run_all profile
[ "$part" = profile ] || run_all soak
[ $status != 0 ] || rm -r "$dir"
exit $status
