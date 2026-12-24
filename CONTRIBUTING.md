# Contributing

Only `rustup` is needed to develop and test locally; the required toolchain and
components are pinned in [rust-toolchain.toml](rust-toolchain.toml).

Run the test suite with:

```sh
cargo test --locked
```

[tests/consumer](tests/consumer) is a separate project that breaks every rule on
purpose. CI runs `cargo dylint` on it, natively and for wasm, to check that the
lints load outside this workspace.

See [.github/workflows/ci.yml](.github/workflows/ci.yml) for the full CI check
suite.
