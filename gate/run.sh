#!/bin/bash
# Checks the rules that `STYLE.md` and `AGENTS.md` set. Exits with 1 if one is broken.
#
#   gate/run.sh            everything: what `quick` does, the tests, Rust, the commits that
#                          `origin/main` does not have, and the proof if they change what it covers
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

test_blood() {
    # Other builds on this machine can make some cases take longer than 30 seconds.
    if BLOOD_TEST_TIMEOUT_MS=120000 blood test --slowest 5 . > "$scratch/tests"; then
        awk '/^(ok )?listed=/ { show = 1 } show' "$scratch/tests"
        "$scratch/gate" blood-tests "$scratch/tests" || fail "blood test floor"
    else
        cat "$scratch/tests"
        fail "blood test"
    fi
}

# Each Cargo profile that runs build.rs must finish using Blood before the test suite takes
# the store lock. Clippy uses a workspace wrapper and can build its own copy of the library.
rust_prepare() {
    (cd trial/soak && cargo check --quiet --all-targets) &&
        (
            cd rust &&
                cargo test --quiet --release --no-run &&
                cargo check --quiet --all-targets &&
                cargo clippy --quiet --all-targets -- -D warnings
        )
}

rust_run() {
    # `compare` needs RocksDB, which takes minutes to build, so its lints are left to its builds.
    (cd compare && cargo fmt --check) || fail "cargo fmt in compare"
    (
        cd trial/soak &&
            cargo fmt --check &&
            cargo clippy --quiet --all-targets -- -D warnings
    ) || fail "trial/soak"
    (
        # In a list, because `set -e` does not count before `||`.
        cd rust &&
            cargo fmt --check &&
            cargo clippy --quiet --all-targets -- -D warnings &&
            (cargo test --quiet --release > "$scratch/rust-tests" ||
                { cat "$scratch/rust-tests"; false; }) &&
            "$scratch/gate" rust-tests 50 "$scratch/rust-tests" &&
            (cargo test --quiet --release --doc > "$scratch/rust-doc" ||
                { cat "$scratch/rust-doc"; false; }) &&
            "$scratch/gate" rust-tests 2 "$scratch/rust-doc" &&
            RUSTDOCFLAGS="-D warnings" cargo doc --quiet --no-deps
    ) || fail rust
    examples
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
    *) sed -n '3,19p' "$0" >&2; exit 2 ;;
esac
[ $status = 0 ] && echo "gate: passed"
exit $status
