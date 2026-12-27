# Contributing

The library owns detection rules and diagnostics. The CLI consumes that API and formats results.
Keep environment hints, optional command metadata, and claims about actual terminal capabilities
separate when proposing a change.

## Setup

Rust 1.88 is the minimum supported version, verified with cargo-msrv and the workspace test suite.
The detection code uses let-chains, which require this version. Raise the MSRV only when a language
feature or dependency needs it, targeting the previous stable release at that time; do not advance
it automatically for every crate release. Use stable Rust for development and nightly rustfmt for
the unstable options in `rustfmt.toml`.

```sh
rustup toolchain install stable --component clippy
rustup toolchain install nightly --component rustfmt
rustup toolchain install 1.88.0
cargo install just --version 1.58.0 --locked
cargo install rumdl --version 0.2.77 --locked
cargo install cargo-docs-rs --version 1.0.4 --locked
```

For dependency policy and workflow security checks, also install:

```sh
cargo install cargo-deny --version 0.20.2 --locked
cargo install zizmor --version 1.32.0 --locked
gh extension install github/gh-actions-lock --pin v0.5.1
```

The versioned utility installs match CI. `actionlint` is needed for workflow syntax checks. Update
utility versions in CI and this guide together. Follow the
[actionlint installation instructions](https://github.com/rhysd/actionlint/blob/main/docs/install.md)
for your platform.

## Development Checks

```sh
just fmt
just check
```

`just check` validates Rust and Markdown formatting, runs workspace tests and doctests, rejects
Clippy warnings, and builds public, private, and docs.rs-style Rustdoc. Use `just docs-rs` to check
published package documentation on its own. Use `just --list` for other focused recipes.
`cargo check -p detect-terminal` provides a quick library check.

Run the CLI with `cargo run -p detect-terminal-cli -- --json --pretty`. It uses environment-only
detection unless `--commands` is supplied.

## Changing Behavior

1. Establish the marker or command behavior from a product reference or recorded observation.
1. State the expected result and how it interacts with existing precedence.
1. Add deterministic regression cases, including relevant failure or ambiguity cases.
1. Implement the smallest coherent change and update the owning API docs and CLI contract.
1. Run the checks appropriate to the change and describe remaining platform or integration gaps.

Follow [Rust conventions](docs/rust-conventions.md), [Writing documentation](docs/documentation.md),
and [Rustdoc contracts](docs/rustdoc.md). Use [Testing](docs/testing.md) to choose evidence and
[Releasing](docs/releasing.md) for release gates. These guides apply to ordinary code changes as
well as dedicated documentation work.

## Dependencies and Releases

Renovate groups compatible Cargo updates and monthly GitHub Actions updates, with a seven-day
cooldown. Compatible Cargo releases update the lockfile and merge once CI passes. Requirements
change only when they exclude the new release. Review those manifest changes for MSRV and public API
impact. Compatible Actions updates merge on their own too.

`.cargo/config.toml` sets the same seven-day wait for Cargo 1.100 and later. To take an urgent fix
sooner, run
`CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update <crate> --precise <version>`.

Run `just deny` to check RustSec advisories, licenses (including development dependencies),
duplicate versions, wildcard requirements, and dependency sources. `deny.toml` permits MIT,
Apache-2.0, and Unicode-3.0 licenses and crates.io registry dependencies. Findings and warnings fail
CI; exceptions must be narrow and explain why they are acceptable.

Run `just zizmor` for workflow security checks and `just ci-check` for workflow syntax. CI runs
zizmor with its pedantic rules and a read-only GitHub token for online audits. Local runs can use
`GH_TOKEN` for the same online coverage; offline-only checks do not establish that coverage.

Actions are locked in `.github/workflows/actions.lock`. See
[GitHub Actions maintenance](docs/github-actions.md) before adding or updating an action, and run
`just lock-check` to verify the lockfile.

Keep fixes and maintenance in reviewable changes. Describe the problem and resulting behavior with
an imperative summary. Include validation and limitations when requesting review. The project is
licensed under MIT OR Apache-2.0; contributions must be compatible with that choice.
