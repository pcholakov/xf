#!/bin/bash
# Checks the rules that `STYLE.md` and `AGENTS.md` set. Exits with 1 if one is broken.
#
#   gate/run.sh            everything: what `quick` does, all Blood and Rust tests, the commits
#                          that `origin/main` does not have, and the proof if they change what it
#                          covers
#   gate/run.sh fast       what `quick` does, the fast Blood and Rust tests; for the inner loop
#   gate/run.sh quick      the source files, `blood check` and `blood lint`; a few seconds
#   gate/run.sh allocs     engine functions with allocator relocations against `gate/allocating.tsv`
#   gate/run.sh map        what each file of the store uses and offers, as Markdown
#   gate/run.sh commits [RANGE]    the messages and changes of these commits, by default those that
#                          `origin/main` does not have
#   gate/run.sh message FILE       the commit about to be made, with its message in FILE
#   gate/run.sh push       puts your commits on top of `origin/main` and pushes them, which runs
#                          everything. One at a time on each machine, so that nobody else's push
#                          makes yours start again
#   gate/run.sh install    makes Git run `quick` and `message` before each commit, and everything
#                          before each push, in every worktree of this repository
#
# A clone has no hooks at first, so the first run of any of these installs them too.
#
# This only runs tools. What breaks a rule is decided in `gate/*.blood`.
set -euo pipefail

cd "$(dirname "$(realpath "$0")")/.."
scratch=$(mktemp -d)
status=0
rust_pid=
blood_pid=

cleanup() {
    local pid
    trap '' INT TERM
    for pid in "$blood_pid" "$rust_pid"; do
        [ -n "$pid" ] || continue
        kill -- "-$pid" 2> /dev/null || true
    done
    for pid in "$blood_pid" "$rust_pid"; do
        [ -n "$pid" ] || continue
        wait "$pid" 2> /dev/null || true
    done
    rm -rf "$scratch"
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

fail() {
    echo "gate: $1 failed" >&2
    status=1
}

timed() {
    local stage=$1 start=$SECONDS result
    shift
    "$@"
    result=$?
    echo "gate: $stage took $((SECONDS - start))s" >&2
    return "$result"
}

build() {
    # A new machine does not have the package that tests use. Blood refuses the workspace then.
    blood pkg fetch > "$scratch/fetch" 2>&1 ||
        { cat "$scratch/fetch"; fail "blood pkg fetch"; exit 1; }
    blood build xf.gate.main -o "$scratch/gate" > "$scratch/build" ||
        { cat "$scratch/build"; fail build; exit 1; }
}

# Every file that Git keeps, or would.
list_all() {
    git ls-files --cached --others --exclude-standard | sort -u | while read -r path; do
        [ ! -e "$path" ] || echo "$path"
    done > "$scratch/all"
}

# Which definition of ours uses which.
list_uses() {
    list_all
    blood map 'xf.*' --all --json > "$scratch/map"
    # The titles of tests have spaces, and nobody uses a test.
    # shellcheck disable=SC2046 # The names are words.
    blood show --callers --json $(blood map 'xf.*' --all --names | grep -v ' ') > "$scratch/uses"
}

# Every planted fault is a patch on the current source; a rotted patch must stop the gate.
planted() {
    local dir patch count=0
    for dir in trial/planted trial/soak/planted; do
        [ -d "$dir" ] || { fail "planted directory $dir missing"; return; }
    done
    while IFS= read -r -d '' patch; do
        count=$((count + 1))
        git apply --check "$patch" || fail "planted patch $patch"
    done < <(find trial/planted trial/soak/planted -type f -name '*.patch' -print0)
    [ "$count" -gt 0 ] || fail "no planted patches found"
}

quick() {
    blood check || { fail "blood check"; exit 1; }
    timed "planted faults" planted
    list_uses
    "$scratch/gate" structure "$scratch/map" "$scratch/uses" "$scratch/all" || fail structure
    "$scratch/gate" links "$scratch/all" || fail links
    "$scratch/gate" presets || fail presets
    while read -r path; do
        case $path in *.blood | *.rs | *.sh | trial/bench-lock | gate/hooks/*) echo "$path" ;; esac
    done < "$scratch/all" > "$scratch/files"
    git rev-list HEAD > "$scratch/commits"
    "$scratch/gate" files "$scratch/files" "$scratch/commits" || fail files
    git ls-files -z > "$scratch/sizes"
    "$scratch/gate" sizes "$scratch/sizes" || fail sizes
    blood lint --json > "$scratch/lints" || true # The report says what it found.
    "$scratch/gate" lints "$scratch/lints" || fail lints
    blood map 'xf.*' --names --kind fn --all > "$scratch/names"
    # shellcheck disable=SC2046 # The names are words.
    blood show --callers --json $(cat "$scratch/names") > "$scratch/calls"
    "$scratch/gate" calls "$scratch/calls" || fail recursion
    # With no verdicts, this only finds survivors whose line is gone.
    "$scratch/gate" verdicts /dev/null > "$scratch/survivors" ||
        { cat "$scratch/survivors"; fail survivors; }
    (cd rust && cargo fmt --check) || fail "rust fmt"
    (cd trial/soak && cargo fmt --check) || fail "soak fmt"
    (cd compare && cargo fmt --check) || fail "compare fmt"
    if git rev-parse --verify origin/main > /dev/null 2>&1 && has_changed '^(rust|embed)/'; then
        (cd rust && cargo clippy --quiet --all-targets -- -D warnings) || fail "rust clippy"
    fi
}

# Whether a file whose path matches the pattern differs from `origin/main`, committed or not.
has_changed() {
    { git diff --name-only "$(git merge-base origin/main HEAD)"
      git ls-files --others --exclude-standard; } | grep -E "$1" > /dev/null
}

prove() {
    has_changed '^engine/(plan|config|store|tests/proof_tests)\.blood$|^proof/' || return 0
    proof/run.sh > "$scratch/proof" 2>&1 || { cat "$scratch/proof"; fail proof/run.sh; }
    tail -n 1 "$scratch/proof"
}

# Says so when the engine changed and `compare/ledger.tsv` has no line for it. It does not fail, as
# measuring takes a machine that others use too.
ledger() {
    local last commits
    last=$(tail -n 1 compare/ledger.tsv | cut -f 2)
    commits=$(git log --oneline "$last..HEAD" -- '*.blood' rust/src \
        ':!*_tests.blood' ':!gate' ':!trial' 2> /dev/null) || return 0
    [ -z "$commits" ] || {
        echo "warning: these changed the engine since compare/ledger.sh last ran, for $last:"
        echo "$commits"
    }
}

commits() {
    local commit
    for commit in $(git rev-list --no-merges --reverse "$1"); do
        git log -1 --format=%B "$commit" > "$scratch/message"
        git show -M --unified=0 --format= "$commit" > "$scratch/diff"
        "$scratch/gate" commit "$(git log -1 --format=%h "$commit")" \
            "$(git log -1 --format='%an <%ae>' "$commit")" "$scratch/message" "$scratch/diff" ||
            fail "commit $commit"
    done
}

message() {
    # Git adds the time after the address.
    local author
    author=$(git var GIT_AUTHOR_IDENT | sed 's/>.*/>/')
    # Everything below this line is the diff that `git commit --verbose` shows.
    sed '/^# -* >8 -*$/,$d' "$1" > "$scratch/message"
    git diff --cached -M --unified=0 > "$scratch/diff"
    "$scratch/gate" commit "new commit" "$author" "$scratch/message" "$scratch/diff" ||
        fail message
}

# Fills $scratch/shard-1..7 with every workspace `*_tests.blood` file, once each.
# Shards 1..4 are the heavy tests that run faster as `--release`; 5..7 hold the rest as `--dev`.
blood_shards() {
    local -a s1=(
        engine/tests/stall_tests.blood
        engine/config_tests.blood
    )
    local -a s2=(disk/export_tests.blood)
    local -a s3=(disk/store_tests.blood)
    local -a s4=(
        disk/tests/simulation_tests.blood
        disk/tests/every_order_tests.blood
        disk/tests/faulty_disk_tests.blood
        disk/tests/export_conformance_tests.blood
    )
    local path h is_heavy
    for path in "${s1[@]}" "${s2[@]}" "${s3[@]}" "${s4[@]}"; do
        if [ ! -f "$path" ]; then
            echo "gate: heavy Blood test file $path is missing" >&2
            return 1
        fi
    done
    printf '%s\n' "${s1[@]}" > "$scratch/shard-1" || return 1
    printf '%s\n' "${s2[@]}" > "$scratch/shard-2" || return 1
    printf '%s\n' "${s3[@]}" > "$scratch/shard-3" || return 1
    printf '%s\n' "${s4[@]}" > "$scratch/shard-4" || return 1
    find engine disk embed gate trial -name '*_tests.blood' > "$scratch/discovered" ||
        return 1
    sort "$scratch/discovered" > "$scratch/all-tests" || return 1
    [ -s "$scratch/all-tests" ] || return 1
    : > "$scratch/shard-5" || return 1
    : > "$scratch/shard-6" || return 1
    : > "$scratch/shard-7" || return 1
    while IFS= read -r path; do
        is_heavy=0
        for h in "${s1[@]}" "${s2[@]}" "${s3[@]}" "${s4[@]}"; do
            if [ "$path" = "$h" ]; then is_heavy=1; break; fi
        done
        [ "$is_heavy" -eq 0 ] || continue
        case $path in
            engine/tests/*_tests.blood) echo "$path" >> "$scratch/shard-6" || return 1 ;;
            engine/*_tests.blood) echo "$path" >> "$scratch/shard-5" || return 1 ;;
            disk/* | embed/* | gate/* | trial/*) echo "$path" >> "$scratch/shard-7" || return 1 ;;
            *)
                echo "gate: Blood test file $path is in no shard" >&2
                return 1
                ;;
        esac
    done < "$scratch/all-tests" || return 1
    cat "$scratch"/shard-{1,2,3,4,5,6,7} > "$scratch/shards-unsorted" || return 1
    sort "$scratch/shards-unsorted" > "$scratch/shards-all" || return 1
    if ! cmp -s "$scratch/all-tests" "$scratch/shards-all"; then
        echo "gate: Blood shards do not cover the workspace test files exactly" >&2
        diff -u "$scratch/all-tests" "$scratch/shards-all" >&2 || true
        return 1
    fi
}

# Stages the full workspace once into `$scratch/db-base` so per-shard Blood 0.0.30 stores have
# `engine/tests/` helpers available when running `disk/` test shards.
blood_stage_base() {
    [ -d "$scratch/db-base" ] && return 0
    if ! BLOOD_DB="$scratch/db-base" blood check > "$scratch/stage" 2>&1; then
        cat "$scratch/stage" >&2
        return 1
    fi
}

# Runs one Blood shard, given its number, with its own verdict database.
run_blood_shard() {
    local n=$1
    local -a files=()
    mapfile -t files < "$scratch/shard-$n"
    if [ "${#files[@]}" -eq 0 ]; then
        : > "$scratch/shard-$n.log"
        return 0
    fi
    cp -a "$scratch/db-base" "$scratch/db-s$n" || return 1
    local -a args=(--slowest 5)
    if [ "$n" -le 4 ]; then
        args+=(--release)
    fi
    BLOOD_DB="$scratch/db-s$n" BLOOD_TEST_TIMEOUT_MS=120000 \
        blood test "${args[@]}" "${files[@]}" > "$scratch/shard-$n.log" 2>&1
}

# Prints how many tests `blood test --list` lists for the targets, failing if none are listed.
blood_expected() {
    local expected
    blood_stage_base || return 1
    rm -rf "$scratch/db-list"
    cp -a "$scratch/db-base" "$scratch/db-list" || return 1
    if ! BLOOD_DB="$scratch/db-list" blood test --list "$@" > "$scratch/list" 2>&1; then
        cat "$scratch/list"
        return 1
    fi
    expected=$(awk '
        /^(ok )?listed=/ {
            for (i = 1; i <= NF; i++) {
                if ($i ~ /^listed=/) {
                    sub(/^listed=/, "", $i)
                    print $i
                }
            }
        }
    ' "$scratch/list" | tail -n 1) || return 1
    if [ -z "$expected" ] || [ "$expected" -eq 0 ]; then
        cat "$scratch/list"
        return 1
    fi
    printf '%s\n' "$expected"
}

# Runs the given Blood shard numbers in parallel, prints their summaries and slowest tests, and
# checks their summed output with the gate.
blood_test_shards() {
    local min=$1 expected=$2
    shift 2
    local -a shards=("$@")
    local -a pids=()
    local -a nums=()
    local -a shard_logs=()
    local i idx failed=0
    for i in "${shards[@]}"; do
        run_blood_shard "$i" &
        pids+=("$!")
        nums+=("$i")
    done
    for idx in "${!pids[@]}"; do
        if ! wait "${pids[$idx]}"; then
            failed=1
            i=${nums[$idx]}
            echo "gate: blood shard $i failed" >&2
            cat "$scratch/shard-$i.log" >&2
        fi
    done
    if [ "$failed" -ne 0 ]; then
        fail "blood test"
        return
    fi
    : > "$scratch/tests" || { fail "blood test"; return; }
    : > "$scratch/slow" || { fail "blood test"; return; }
    for i in "${shards[@]}"; do
        if [ ! -f "$scratch/shard-$i.log" ]; then
            echo "gate: blood shard $i has no log" >&2
            fail "blood test"
            return
        fi
        if [ -s "$scratch/shard-$i" ]; then
            shard_logs+=("$scratch/shard-$i.log")
        fi
        cat "$scratch/shard-$i.log" >> "$scratch/tests" ||
            { fail "blood test"; return; }
        awk '/^ *[0-9]+ ms  / {
            ms = $1
            line = $0
            sub(/^ */, "", line)
            print ms "\t" line
        }' "$scratch/shard-$i.log" >> "$scratch/slow" ||
            { fail "blood test"; return; }
    done
    echo "gate: blood shard summaries:" >&2
    awk '/^(ok )?listed=/ { print "    " $0 }' "$scratch/tests" >&2
    if [ -s "$scratch/slow" ]; then
        sort -k1,1nr "$scratch/slow" | head -n 5 > "$scratch/top" || true
        echo "gate: slowest tests:" >&2
        cut -f2- "$scratch/top" >&2
    fi
    if [ "${#shard_logs[@]}" -eq 0 ]; then
        echo "gate: no nonempty blood shards ran" >&2
        fail "blood test floor"
        return
    fi
    "$scratch/gate" blood-tests "$min" "$expected" "${shard_logs[@]}" ||
        fail "blood test floor"
}

test_blood() {
    if ! blood_shards; then
        fail "blood shards"
        return
    fi
    local expected
    if ! expected=$(blood_expected .); then
        fail "blood test --list"
        return
    fi
    blood_test_shards 400 "$expected" 1 2 3 4 5 6 7
}

test_blood_fast() {
    if ! blood_shards; then
        fail "blood shards"
        return
    fi
    cat "$scratch/shard-5" "$scratch/shard-6" "$scratch/shard-7" > "$scratch/fast-files"
    local -a files=()
    mapfile -t files < "$scratch/fast-files"
    if [ "${#files[@]}" -eq 0 ]; then
        fail "no fast Blood tests"
        return
    fi
    local expected
    if ! expected=$(blood_expected "${files[@]}"); then
        fail "blood test --list"
        return
    fi
    blood_test_shards 350 "$expected" 5 6 7
}

# Each Cargo profile that runs build.rs must finish using Blood before the test suite takes
# the store lock. Clippy uses a workspace wrapper and can build its own copy of the library.
rust_prepare() {
    (
        cd trial/soak &&
            cargo check --quiet --all-targets &&
            cargo clippy --quiet --all-targets -- -D warnings &&
            cargo test --quiet --bin xf-soak -- \
                --skip a_map_that_gets_the_records_holds_what_the_model_says
    ) &&
        (
            cd rust &&
                cargo test --quiet --release --no-run --all-targets &&
                cargo build --quiet --release --examples &&
                RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --quiet &&
                cargo clippy --quiet --all-targets -- -D warnings
        )
}

# Prints the names of every Rust integration test target, from cargo metadata.
rust_test_targets() {
    (
        cd rust &&
            cargo metadata --no-deps --format-version 1
    ) > "$scratch/rust-meta" || return 1
    "$scratch/gate" cargo-tests "$scratch/rust-meta" > "$scratch/rust-targets" ||
        return 1
    [ -s "$scratch/rust-targets" ] || return 1
}

# Runs one Rust test target in the background and writes its output to a file for its label.
# `lib` is --lib, `doc` is --doc, and `int-NAME` is --test NAME. The prefix keeps names apart.
run_rust_target() {
    local label=$1
    local -a args=(--quiet --release)
    case $label in
        lib) args+=(--lib) ;;
        doc) args+=(--doc) ;;
        int-*) args+=(--test "${label#int-}") ;;
        *) return 1 ;;
    esac
    (cd rust && cargo test "${args[@]}") > "$scratch/rust-$label.out" 2>&1
}

# Runs the named Rust test targets in parallel. `lib` is --lib, `doc` is --doc, and `int-NAME` is
# --test NAME. Checks every exit code, sums the results, and checks floors.
rust_tests() {
    local floor=$1 doc_floor=$2
    shift 2
    local -a labels=("$@")
    local -a pids=()
    local label failed=0 idx out
    for label in "${labels[@]}"; do
        run_rust_target "$label" &
        pids+=("$!")
    done
    for idx in "${!pids[@]}"; do
        if ! wait "${pids[$idx]}"; then
            failed=1
            label=${labels[$idx]}
            echo "gate: Rust test $label failed" >&2
            cat "$scratch/rust-$label.out" >&2
        fi
    done
    if [ "$failed" -ne 0 ]; then
        fail rust
        return
    fi
    : > "$scratch/rust-tests"
    : > "$scratch/rust-doc"
    for label in "${labels[@]}"; do
        out=$scratch/rust-$label.out
        if [ "$label" = doc ]; then
            cat "$out" >> "$scratch/rust-doc"
        else
            cat "$out" >> "$scratch/rust-tests"
        fi
    done
    "$scratch/gate" rust-tests "$floor" "$scratch/rust-tests" || fail rust
    "$scratch/gate" rust-tests "$doc_floor" "$scratch/rust-doc" || fail rust
}

rust_run() {
    # `compare` needs RocksDB, which takes minutes to build, so its lints are left to its builds.
    (cd compare && cargo fmt --check) || fail "cargo fmt in compare"
    (cd trial/soak && cargo fmt --check) || fail "trial/soak"
    (
        cd rust &&
            cargo fmt --check &&
            RUSTDOCFLAGS="-D warnings" cargo doc --quiet --no-deps
    ) || fail rust
    if ! rust_test_targets; then
        fail rust
        return
    fi
    local -a targets=(lib doc)
    local name
    while IFS= read -r name; do
        [ -n "$name" ] || continue
        targets+=("int-$name")
    done < "$scratch/rust-targets"
    rust_tests 50 2 "${targets[@]}"
    examples
}

rust_fast() {
    (cd compare && cargo fmt --check) || fail "cargo fmt in compare"
    (
        cd trial/soak &&
            cargo fmt --check &&
            cargo clippy --quiet --all-targets -- -D warnings
    ) || fail "trial/soak"
    (
        cd rust &&
            cargo fmt --check &&
            cargo clippy --quiet --all-targets -- -D warnings &&
            RUSTDOCFLAGS="-D warnings" cargo doc --quiet --no-deps
    ) || fail rust
    if ! rust_test_targets; then
        fail rust
        return
    fi
    rust_tests 40 2 lib int-env int-handles int-os_faults int-staggered int-transactions doc
}

# Runs each example of the crate, and shows what it printed if it fails.
examples() {
    local path name args
    for path in rust/examples/*.rs; do
        name=$(basename "$path" .rs) args=()
        # It measures single calls, so it has to be told which.
        [ "$name" != cost ] || args=("$scratch/cost" table 100)
        (cd rust && timeout --foreground 60 cargo run --quiet --release --example "$name" -- \
            ${args[@]+"${args[@]}"}) \
            > "$scratch/example" 2>&1 || { cat "$scratch/example"; fail "example $name"; }
    done
}

# Builds the Blood tutorial as somebody else's project, which gets the store from HEAD by Git. Blood
# is stricter with such packages than with members of a workspace.
dependent() {
    local head repository
    head=$(git rev-parse HEAD) repository=file://$PWD
    (
        unset BLOOD_DB $(git rev-parse --local-env-vars)
        export BLOOD_PKG_ALLOW_LOCAL=1 BLOOD_PKG_CACHE=$scratch/packages
        # This directory is outside the workspace, so nothing else says which Blood to use.
        BLOOD_TOOLCHAIN=$(sed -n 's/.*toolchain: "\([^"]*\)".*/\1/p' workspace.blood)
        export BLOOD_TOOLCHAIN
        { echo "namespace demo"
          sed -n '/^```blood$/,/^```$/{/^```/d;p}' docs/BLOOD_TUTORIAL.md; } > "$scratch/demo.blood"
        blood new "$scratch/demo" && git init -q "$scratch/demo" &&
            cd "$scratch/demo" && mv "$scratch/demo.blood" main.blood &&
            blood pkg add "$repository" --rev "$head" --name xf --path engine &&
            blood pkg add "$repository" --rev "$head" --name xf.disk --path disk \
                --caps Fs --allow-ffi &&
            blood build demo.main -o "$scratch/demo/demo"
    ) > "$scratch/dependent" 2>&1 ||
        { cat "$scratch/dependent"; fail "the store as a dependency"; }
}

# Checks that no new `engine/` function introduces an allocator relocation.
allocs() {
    blood profile --alloc --json --runs 1 --warmup 0 --allow-exit 0,1 --limit 1000 \
        xf.trial.main -- phases /dev/null > "$scratch/alloc" ||
        { cat "$scratch/alloc"; fail "blood profile --alloc"; return; }
    "$scratch/gate" allocating "$scratch/alloc" || fail allocating
}

# The inner-loop tier: quick checks, fast Blood shards, and the fast Rust targets in parallel.
fast() {
    timed build build
    timed quick quick
    timed allocs allocs
    set -m
    (
        exec 9>&-
        status=0
        timed "fast blood" test_blood_fast
        exit "$status"
    ) &
    blood_pid=$!
    set +m
    set -m
    (
        exec 9>&-
        status=0
        timed "fast rust" rust_fast
        exit "$status"
    ) > "$scratch/rust.out" 2>&1 &
    rust_pid=$!
    set +m
    wait "$blood_pid" || status=1
    blood_pid=
    if [ -n "$rust_pid" ]; then
        rust_result=0
        wait "$rust_pid" || rust_result=$?
        rust_pid=
        if [ "$rust_result" -eq 0 ]; then
            tail -n 1 "$scratch/rust.out" >&2
        else
            cat "$scratch/rust.out" >&2
            fail rust
        fi
    fi
}

install() { git config --local core.hooksPath gate/hooks; }

if ! git config --local core.hooksPath > "$scratch/hooks"; then
    install
    echo "gate: installed. Git now runs it before each commit and push in this clone."
fi

case ${1:-all} in
    all)
        timed build build
        timed quick quick
        timed allocs allocs
        timed commits commits origin/main..HEAD
        if timed "rust prepare" rust_prepare; then
            # Give the worker its own process group. Only the gate keeps the push lock.
            set -m
            (
                exec 9>&-
                status=0
                timed rust rust_run
                exit "$status"
            ) > "$scratch/rust.out" 2>&1 &
            rust_pid=$!
            set +m
        else
            fail "rust prepare"
        fi
        # A wait is interruptible even when a signal is sent only to the gate.
        set -m
        (
            exec 9>&-
            status=0
            timed "blood test" test_blood
            exit "$status"
        ) &
        blood_pid=$!
        set +m
        wait "$blood_pid" || status=1
        blood_pid=
        if [ -n "$rust_pid" ]; then
            rust_result=0
            wait "$rust_pid" || rust_result=$?
            rust_pid=
            if [ "$rust_result" -eq 0 ]; then
                tail -n 1 "$scratch/rust.out" >&2
            else
                cat "$scratch/rust.out" >&2
                fail rust
            fi
        fi
        timed dependent dependent
        timed proof prove
        timed ledger ledger
        ;;
    fast) fast ;;
    quick) build; quick ;;
    allocs) build; allocs ;;
    map)
        build
        list_uses
        "$scratch/gate" map "$scratch/map" "$scratch/uses" "$scratch/all"
        exit
        ;;
    commits) build; commits "${2:-origin/main..HEAD}" ;;
    message) file=$(realpath "$2"); build; message "$file" ;;
    install) install ;;
    push)
        # In one place for all clones on this machine, which would only race each other.
        exec 9> "${XDG_RUNTIME_DIR:-/tmp}/xf-gate-push.lock"
        flock 9
        git fetch --quiet origin main
        git rebase --quiet --autostash origin/main
        git push origin HEAD:main
        exit
        ;;
    *) awk 'NR >= 3 && /^set -euo/ { exit } NR >= 3 { print }' "$0" >&2; exit 2 ;;
esac
[ $status = 0 ] && echo "gate: passed"
exit $status
