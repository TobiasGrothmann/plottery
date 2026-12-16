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
cargo kani -p plottery_lib --no-default-features --output-format terse --jobs 4 -Z stubbing "${harnesses[@]}"
