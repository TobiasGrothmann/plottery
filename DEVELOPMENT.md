# Development

## Build from source

```sh
cargo build                  # whole workspace
cargo install --path cli     # the plottery CLI from this checkout
```

The editor needs the [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started) (`dx`):

```sh
cd editor
dx serve                     # dev build with hot reload of the editor itself
```

The server is built on the Raspberry Pi, see [server/README.md](server/README.md).

## Projects against a local checkout

New projects use the published crates by default. To make a project depend on this checkout instead:

```sh
plottery set-home /path/to/plottery          # once, saved in Plottery's config file
plottery new sketches my_sketch -l home      # depends on that checkout's lib and runtime
```

`-l <PATH>` uses any other checkout. The config file is read by the CLI and the editor; where it is
and how the `PLOTTERY_HOME` environment variable overrides it: `project/src/plottery_config.rs`.

## Examples

`examples/` holds the small projects shown in the README. They depend on this checkout by path, so they always use the current API.

```sh
cargo run -p plottery_cli -- run examples/spiral    # run one, or open its folder in the editor
./scripts/check_examples.sh                         # clippy, render, compare with the committed drawings
./scripts/check_examples.sh --update                # rewrite reference.svg and preview.png instead
```

The check fails when an example's svg differs from its committed `reference.svg` and keeps the new renders in `target/examples/changed/`. Look at them: if the change is intended, run `--update` and commit the files, otherwise fix the code. `preview.png` is only the image for the README (which shows `spiral` from a hosted image), so a renderer update that changes pixels fails nothing.

Create a new example with `plottery new examples <name> -l ../../.. --no-git`, then delete its `AGENTS.md`, and write its first reference with `--update`.

## Tests

```sh
cargo test --workspace
```

The `lib`, `runtime` and `project` READMEs are their crates' docs.rs front pages, so their code blocks run as doctests too. Links in them must be absolute GitHub URLs, docs.rs does not resolve relative ones.

## Kani proofs

[Kani](https://model-checking.github.io/kani/) checks a property for every input instead of sampled ones. The lib uses it for integer and comparison logic, like index bounds, lookup tables and type invariants. It only approximates `sin`, `cos`, `sqrt` and `%` on floats, and proofs with several float divisions do not finish, so that geometry is covered by seeded tests against a reference (brute force or the same maths in `f64`). The same goes for proofs that compare two float computations: that an addition keeps the order of two numbers takes about a minute, anything about products does not finish. Code behind string formatting, hash maps or sublayers is out of reach too, and so is code that can build an `anyhow` error: capturing its backtrace reaches `catch_unwind`, which crashes the compiler of Kani 0.68 ([kani#4813](https://github.com/model-checking/kani/issues/4813), fixed after that release).

```sh
cargo install --locked kani-verifier && cargo kani setup   # once
./scripts/kani.sh                 # all proofs
./scripts/kani.sh ring_cells      # proofs whose name contains this
```

The proofs of `foo.rs` are in `foo_kani.rs` next to it, included from the end of `foo.rs` so they can use private items:

```rust
#[cfg(kani)]
#[path = "foo_kani.rs"]
mod kani_proofs;
```

Loops need a bound (`#[kani::unwind(n)]`), and inputs a range that keeps the solver fast; say in a comment what a range leaves out. Inputs that many proofs share, like `any_v2` and `any_rect`, are in `lib/src/kani_inputs.rs`.

## Pre-Release Checks

Before releasing, validate (tests, clippy, examples, docs) with:

```sh
./scripts/pre_release_checks.sh
```

## Release

```sh
cargo release <patch|minor> --execute                   # Publish crates to crates.io and build editor DMG
./scripts/release_editor.sh <version> true             # Upload DMG to GitHub
```

All crates share one version and are released together. `cargo release` publishes them in dependency order, so `plottery_runtime_macros` and `plottery_runtime` go out before `plottery_project`. Use `patch` when nothing breaks for existing projects, and `minor` for breaking changes: projects depend on `^0.x`, so a minor bump leaves them on the old version until they are updated.

The `cargo release` command automatically builds the DMG via pre-release-hook but does not upload it. You must manually run the upload script afterwards with the same version number.
