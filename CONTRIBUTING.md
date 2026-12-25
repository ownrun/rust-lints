# Contributing

Only `rustup` is needed. The toolchain and components are pinned in
[rust-toolchain.toml](rust-toolchain.toml).

```sh
cargo fmt --all --check
rustfmt --edition "$(awk -F'"' '/^edition = / { print $2; exit }' Cargo.toml)" --check lints/*/ui/*.rs lints/*/ui/auxiliary/*.rs
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked
```

`cargo test` runs the UI tests in `lints/*/ui`. `cargo fmt` does not see those
fixtures, so the `rustfmt` line is required.
[tests/consumer](tests/consumer) is a separate project that breaks every rule on
purpose. CI runs `cargo dylint` on it, natively and for wasm, to check that the
lints load outside this workspace. Usage and lint configuration for a consuming
workspace are in [README.md](README.md).
[CI](.github/workflows/ci.yml) also installs `cargo-dylint` and runs
`cargo deny check`.
