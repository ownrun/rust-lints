# Contributing

Only `rustup` is needed to develop and test locally; the required toolchain and
components are pinned in [rust-toolchain.toml](rust-toolchain.toml).

Run the test suite with:

```sh
cargo test --locked
```

See [.github/workflows/ci.yml](.github/workflows/ci.yml) for the full CI check
suite.
