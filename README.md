# Rust lints

Two [Dylint](https://github.com/trailofbits/dylint) libraries for Cargo workspaces.

| Library | Lint | Default | Checks |
| --- | --- | --- | --- |
| [typed_errors](lints/typed-errors) | `untyped_result_error` | Forbid | Functions and methods returning `Result` with `String`, `&str` or `()` errors |
| [functional_iteration](lints/functional-iteration) | `prefer_functional_iteration` | Warn | Handwritten `for`, `while` and `while let` loops |

The error check resolves aliases, associated types and async outputs. It follows
`Option` and the success type of `Result`. Other error types do not have to
implement `std::error::Error` to pass. Plain `loop` and macro-generated loops
are outside the iteration check.

## Use in a workspace

Add this to the root `Cargo.toml`. Replace `<commit-sha>` with the full commit
SHA of a [release](https://github.com/ownrun/rust-lints/releases).

```toml
[workspace.metadata.dylint]
libraries = [
  { git = "https://github.com/ownrun/rust-lints", rev = "<commit-sha>", pattern = "lints/*" },
]
```

With rustup installed, run these commands from the workspace root.

```sh
cargo install --locked --version 6.7.0 cargo-dylint dylint-link
cargo dylint --all --workspace -- --locked --all-targets
```

Select a single library with `--lib typed_errors` or `--lib functional_iteration`
in place of `--all`. Set `DYLINT_RUSTFLAGS=-Fprefer-functional-iteration` to
reject loops. Run Dylint separately for each additional target or feature set.

## Develop

Install the tools above and run the following in this repository. The
[toolchain](rust-toolchain.toml) pins the compiler used by both libraries.

```sh
cargo fmt --all --check
cargo test --locked
```

Licensed under [Apache-2.0](LICENSE).
