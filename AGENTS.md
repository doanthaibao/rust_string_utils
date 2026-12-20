# rust_string_utils

Rust port of `org.apache.commons.lang3.StringUtils`.

## Commands

- Test (unit + doc tests): `cargo test`
- Lint: `cargo clippy --all-targets`
- Format a single file: `rustfmt --edition 2021 src/utils/<file>.rs` (older files are not rustfmt-clean, so avoid `cargo fmt` on the whole crate)

## Conventions

- One module per feature group in `src/utils/`, declared and re-exported at the crate root in `src/lib.rs`, and listed in `README.md`.
- CI (`.github/workflows/rust.yml`) fails when line coverage is below 100%, so every new line needs a unit test.
- CI publishes to crates.io when the version in `Cargo.toml` is bumped on `master`. Do not bump it unless a release is intended.
- Newer functions take `&str`, count positions in characters, and return `Option`/`Result` instead of `-1` or panics.
