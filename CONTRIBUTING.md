# Contributing

Thanks for helping. Keep changes small and focused.

## Setup

```bash
git clone https://github.com/cumulus13/portscope
cd portscope
cargo test --locked
```

Rust 1.95 or newer is required. On macOS install the Command Line Tools first.

## Before opening a PR

```bash
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
```

CI runs the same checks on Linux, Windows and macOS.

## Guidelines

* No shelling out to `netstat`, `lsof`, `ss`, `wmic` or PowerShell. Use OS APIs through crates.
* Keep `render` pure (strings in, strings out) and cover new output with unit tests.
* Anything platform specific needs a note in `docs/PLATFORMS.md`.
* Public items need doc comments (`missing_docs` is a warning).
* Add a line to `CHANGELOG.md` under `[Unreleased]`.
* Add well-known ports to `src/services.rs` in sorted order; a test enforces ordering.

## Commit style

Imperative summary, e.g. `render: align wide emoji in table header`.
