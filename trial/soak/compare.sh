#!/bin/bash
# Compares two commits of the store on the same records: what they define, and what it costs them.
#
#   compare.sh OLD NEW [DIR]
#
# Each is a commit, or `.` for the files as they are. First, one store of each takes 47,000 records
# at 1/64 of the full size, without readers, once alone and once with a helper. The numbers without
# a helper repeat exactly. With one, they depend a little on who does which work. Then 300 small
# stores of each have settings and records that follow from a seed: see `src/cases.rs`.
#
# Roots at the same record must be equal, unless the change is meant to change what is stored. This
# says where they begin to differ, and fails.
#
# It takes about 4 minutes and 2 GiB in DIR, which must not exist.
set -euo pipefail
[ $# -ge 2 ] || { sed -n '4p' "$0" >&2; exit 2; }
cd "$(dirname "$0")"
root=$(git rev-parse --show-toplevel) dir=${3:-/dev/shm/xf-compare}
mkdir "$dir"

# The program is the same for both, but for how it reads a manifest.
make() {
    local name=$1 commit=$2 to=$dir/$1
    git clone -q --no-checkout "$root" "$to"
    if [ "$commit" = . ]; then
        git -C "$root" ls-files -z --cached --others --exclude-standard |
            tar -C "$root" --null --files-from=- --ignore-failed-read -cf - | tar -C "$to" -xf -
    else
        git -C "$to" checkout -q --detach "$(git rev-parse "$commit^{commit}")"
    fi
    mkdir -p "$to/trial/soak"
    [ ! -f "$to/trial/soak/src/files.rs" ] || cp "$to/trial/soak/src/files.rs" "$to.files.rs"
    rm -rf "$to/trial/soak/src"
    cp -r src Cargo.toml Cargo.lock limits.tsv "$to/trial/soak/"
    [ ! -f "$to.files.rs" ] || mv "$to.files.rs" "$to/trial/soak/src/files.rs"
    (cd "$to/trial/soak" && cargo build --quiet --release --features small)
}
run() {
    local soak=$dir/$1/trial/soak/target/release/xf-soak
    "$soak" measure dir="$dir/$1.store" > "$dir/$1.tsv"
    "$soak" cases dir="$dir/$1.cases" seed=1 count=300 jobs=4 roots="$dir/$1.cases.roots" \
        > "$dir/$1.cases.log" || { cat "$dir/$1.cases.log" >&2; return 1; }
}
make old "$1" && make new "$2"
run old & old=$!
run new & new=$!
wait $old
wait $new

paste "$dir/old.tsv" "$dir/new.tsv" | awk -F'\t' '
    BEGIN { printf "%-42s %15s %15s %9s\n", "", "old", "new", "change" }
    { printf "%-42s %15.0f %15.0f %+8.2f%%\n", $1, $2, $4, $2 ? ($4 - $2) * 100 / $2 : 0 }'

# Says how many roots two files have in common, and the first that differ.
status=0
roots() {
    awk -v what="$1" '
        NR == FNR { old[$(NF - 1)] = $NF; next }
        $(NF - 1) in old { both++; if (old[$(NF - 1)] != $NF) { other++; if (!at) at = $(NF - 1) } }
        END {
            if (!both) { print what ": no roots at the same record"; exit 1 }
            if (other) { print what ": " other " of " both " roots differ, first at " at; exit 1 }
            print what ": all " both " roots are equal"
        }' "$2" "$3" || status=1
}
roots "the large store" "$dir/old.store/roots-0" "$dir/new.store/roots-0"
roots "with a helper" "$dir/old.store/roots-0" "$dir/new.store/roots-1"
roots "300 small stores" "$dir/old.cases.roots" "$dir/new.cases.roots"
[ $status != 0 ] || rm -r "$dir"
exit $status
