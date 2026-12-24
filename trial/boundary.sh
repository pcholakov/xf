#!/bin/bash
# Calls the C interface with anything, from four threads, with a sanitizer in the store:
#
#   trial/boundary.sh address 0:100000
#
# The sanitizer is `address` or `undefined`, and the seeds are START:COUNT. A failure names its
# seed. Then it reads short values where the store lent them, and compares the crate with a model.
# Rust's own code is not checked, only the store's and what crosses between them.
set -euo pipefail
sanitizer=$1 seeds=$2
cd "$(dirname "$0")/../rust"
export XF_SANITIZER=$sanitizer XF_BOUNDARY_SEEDS=$seeds
export RUSTFLAGS="-Clinker=clang -Clink-arg=-fsanitize=$sanitizer"
export UBSAN_OPTIONS=halt_on_error=1
# A store that has trapped keeps its memory, so leaks are expected.
export ASAN_OPTIONS=detect_leaks=0
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-target}/$sanitizer
cargo test --release --lib
cargo test --release --test embedding shortest_values
cargo test --release --test model
