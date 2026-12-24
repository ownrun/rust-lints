# Rust lints

Custom [Dylint](https://github.com/trailofbits/dylint) lint libraries for Cargo workspaces.

| Library | Lint | Default | Checks |
| --- | --- | --- | --- |
| [typed_errors](lints/typed-errors) | `untyped_result_error` | Forbid | Functions and methods returning `Result` with `String`, `&str` or `()` errors |
| [functional_iteration](lints/functional-iteration) | `prefer_functional_iteration` | Warn | Handwritten `for`, `while` and `while let` loops that do not await |
| [qualified_macros](lints/qualified-macros) | `unqualified_macro` | Deny | Calls to configured macros without their full path |

The error check resolves aliases, associated types and async outputs, including
`Box<dyn Future>`, pinned or not, and `#[async_trait]` methods. It follows
`Option` and the success type of `Result`, and skips trait impl methods when the
trait itself fixes the error type. Other error types do not have to implement
`std::error::Error` to pass. Plain `loop`, macro-generated loops and loops that
`.await` on each iteration are outside the iteration check.

The macro check does nothing until you list macros in `dylint.toml` in the
workspace root. Name the crate that defines the macro, not one that re-exports it.
It checks macros that expand to expressions or statements. A path that matches no
macro is ignored without a warning, so check the spelling.

```toml
[qualified_macros]
macros = ["anyhow::bail"]
```

To rewrite existing calls, run
`cargo dylint --fix --lib qualified_macros --workspace -- --all-targets`.
Then remove the imports it leaves unused.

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

Select a single library in place of `--all` with `--lib` and its name from the
table, such as `--lib typed_errors`. Set `DYLINT_RUSTFLAGS=-Fprefer-functional-iteration` to
reject loops. Run Dylint separately for each additional target or feature set.

See [CONTRIBUTING.md](CONTRIBUTING.md) for local development. Licensed under
[Apache-2.0](LICENSE).
