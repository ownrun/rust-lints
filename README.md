# Rust lints

Two [Dylint](https://github.com/trailofbits/dylint) libraries for Cargo workspaces.

| Library | Lint | Default | Checks |
| --- | --- | --- | --- |
| [typed_errors](lints/typed-errors) | `untyped_result_error` | Forbid | Functions and methods returning `Result` with `String`, `&str` or `()` errors |
| [functional_iteration](lints/functional-iteration) | `prefer_functional_iteration` | Warn | Handwritten `for`, `while` and `while let` loops |

The error check resolves aliases, associated types and async outputs, follows
`Option` and the success type of `Result`, and skips trait impl methods when the
trait itself fixes the error type. Other error types do not have to implement
`std::error::Error` to pass. Plain `loop` and macro-generated loops are outside
the iteration check.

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
cargo install --locked cargo-dylint
cargo dylint --all --workspace -- --locked --all-targets
```

Select a single library with `--lib typed_errors` or `--lib functional_iteration`
in place of `--all`. Set `DYLINT_RUSTFLAGS=-Fprefer-functional-iteration` to
reject loops. Run Dylint separately for each additional target or feature set.

## Develop

Only `rustup` is needed to run tests locally; the required toolchain and
components are pinned in [rust-toolchain.toml](rust-toolchain.toml). All local
and CI checks live in [Makefile](Makefile):

```sh
make test   # or: cargo test --locked
make check  # full CI check suite (requires cargo-deny)
```

Licensed under [Apache-2.0](LICENSE).
