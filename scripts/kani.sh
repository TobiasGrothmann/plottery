#!/usr/bin/env bash

# Runs the Kani proofs of plottery_lib: all of them, or those whose name contains one of the arguments.
# Setup: see DEVELOPMENT.md "Kani proofs".

set -e

cd "$(dirname "$0")/.."

harnesses=()
for name in "$@"; do
    harnesses+=(--harness "$name")
done

# stubbing: some proofs replace a function by "any result", see `#[kani::stub]`
# harness-timeout: a proof that does not finish fails instead of blocking the run
cargo kani -p plottery_lib --output-format terse --jobs 4 -Z stubbing -Z unstable-options --harness-timeout 10m "${harnesses[@]}"
