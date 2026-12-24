#!/bin/bash
# Checks the proof that compaction keeps up, and compares its model with what the code does:
#
#   proof/run.sh
#
# Needs Nix, which gets the version of Lean that the proof was written for.
set -euo pipefail
cd "$(dirname "$0")/.."
nixpkgs=github:NixOS/nixpkgs/1e69be93f90631933f1b6cb823bc985c152d2575
results=$(mktemp)
trap 'rm -f "$results"' EXIT
XF_PROOF=$results blood test engine/tests/proof_tests.blood
nix shell "$nixpkgs#lean4" --command lean -DwarningAsError=true --run proof/budget.lean "$results"
