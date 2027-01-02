#!/bin/bash
# Runs the in-memory deterministic performance nemesis (fixed adversarial probes plus an
# evolutionary lineage-guided cliff search):
#
#   trial/nemesis.sh [SEED] [GENERATIONS]
#
# Runs in seconds with no disk I/O jitter.
set -euo pipefail
cd "$(dirname "$0")/.."
seed=${1:-1}
generations=${2:-12}
bin=/tmp/xf-trial-nemesis
trap 'rm -f "$bin"' EXIT
blood build --release xf.trial.main -o "$bin"
"$bin" nemesis "$seed" "$generations"
