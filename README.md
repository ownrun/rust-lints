# Rust lints

Custom [Dylint](https://github.com/trailofbits/dylint) lint libraries for Cargo workspaces.

| Library | Lint | Default | Checks |
| --- | --- | --- | --- |
| [typed_errors](lints/typed-errors) | `untyped_result_error` | Forbid | Functions and methods returning `Result` with `String`, `&str` or `()` errors |
| [functional_iteration](lints/functional-iteration) | `prefer_functional_iteration` | Warn | Handwritten `for`, `while` and `while let` loops that do not await |
| [qualified_macros](lints/qualified-macros) | `unqualified_macro` | Deny | Calls to configured macros without their full path |
| [error_text](lints/error-text) | `error_text_matching` | Deny | Code that compares or searches the text of an error |

The error check resolves aliases, associated types and async outputs, including
`Box<dyn Future>`, pinned or not, and `#[async_trait]` methods. It follows
`Option` and the success type of `Result`, and skips a trait impl method only
when the trait signature itself fixes that untyped error. An impl that picks
`String`, `&str` or `()` for an associated error, such as `TryFrom` or
`FromStr`, is still checked. Other error types do not have to implement
`std::error::Error` to pass. Plain `loop`, macro-generated loops and loops that
`.await` on each iteration are outside the iteration check.

The error text check covers `err.to_string()`, `format!("{err}")` and immutable
variables that hold either, for types that implement `std::error::Error` and for
`anyhow::Error`. It skips test builds, because tests may check the wording that
people see. Changing the text for display and comparing the texts of two errors
are allowed. The check does not follow text through a function call, a closure
parameter or a struct field.

## Use in a workspace

Add the libraries in the root `Cargo.toml`. Replace `<commit-sha>` with the full
commit SHA of a [release](https://github.com/ownrun/rust-lints/releases).

```toml
[workspace.metadata.dylint]
libraries = [
  { git = "https://github.com/ownrun/rust-lints", rev = "<commit-sha>", pattern = "lints/*" },
]
```

`pattern` is a library directory, or an array of them. Use `lints/typed-errors`,
`lints/functional-iteration`, `lints/qualified-macros` or `lints/error-text` to
load one rule. The
same `libraries` array can live in a root `dylint.toml` instead of `Cargo.toml`,
but not in both.

With rustup installed, run these commands from the workspace root.

```sh
cargo install --locked cargo-dylint
cargo dylint --all --workspace -- --locked --all-targets
```

`--lib` and a library name from the table, such as `--lib typed_errors`, checks
one loaded library. `cargo dylint list --all` prints each lint's name, default
level and description. `-p <name>` checks one package. Run Dylint separately
for each additional target or feature set.

## Configure

`unqualified_macro` is the only lint with settings. It does nothing until
`dylint.toml` in the workspace root lists macros. The table name is the library
name, `qualified_macros`, not the lint name. Name the crate that defines the
macro, not one that re-exports it. The check covers macros that expand to
expressions or statements. A path that matches no macro is ignored without a
warning, so check the spelling. Unknown keys in that table are an error.

```toml
[qualified_macros]
macros = ["anyhow::bail"]
```

To rewrite existing calls, run
`cargo dylint --fix --lib qualified_macros --workspace -- --all-targets`.
Then remove the imports it leaves unused.

The other libraries have no `dylint.toml` settings. Loading a library turns
its lint on at the default in the table. Set the level with `DYLINT_RUSTFLAGS`.
Avoid `RUSTFLAGS`: Cargo also passes it to a normal `cargo check`, which reports
these lints as unknown.

Commit the flags in the consuming workspace's `.cargo/config.toml`, not in
`Cargo.toml`. A normal `cargo check` does not read this variable:

```toml
[env]
DYLINT_RUSTFLAGS = "-W untyped_result_error -D prefer_functional_iteration"
```

Cargo injects `[env]` into the rustc process Dylint wraps. A value already set
in the shell wins. Use `{ value = "...", force = true }` to ignore the shell.
With `--lib`, flags for lints in the other libraries are reported as unknown
lints, which is an error under `-D warnings`. Use `--all` with committed flags,
or override the variable for that run.

For one run, set the variable in the shell instead:

```sh
DYLINT_RUSTFLAGS='-D warnings' cargo dylint --all --workspace -- --locked --all-targets
```

`-D warnings` turns the iteration warning into an error. It does not lower a
forbid.

| Level | Flag | Effect |
| --- | --- | --- |
| Allow | `-A` | Off |
| Warn | `-W` | Warning |
| Deny | `-D` | Error; a later attribute can still change it |
| Forbid | `-F` | Error; a later attribute cannot lower it |

On the command line, rustc accepts the lint name with underscores or hyphens.
Attributes require the underscore names from the table at the top.

`untyped_result_error` starts at forbid. `#[allow]`, `#[expect]` and `#[warn]`
cannot lower it: rustc reports E0453. `#[deny]` is accepted, but the forbid
still holds. Pass `-A`, `-W` or `-D` in `DYLINT_RUSTFLAGS` for that run. `-F`,
whether from that variable or from Cargo's `[lints]` table, cannot be lowered
later. The variable applies to every package in the invocation; check a package
on its own with `-p <name>` when it needs a different level.

Cargo forwards `[workspace.lints.rust]` and `[lints.rust]` on a Dylint run,
because those entries become the same flags. Prefer `DYLINT_RUSTFLAGS`: a
normal `cargo check` does not load these lints, so the same `[lints]` entries
are reported as unknown lints. `DYLINT_RUSTFLAGS` is appended after Cargo's
flags and overrides them, except it cannot override an earlier `-F`.

`prefer_functional_iteration` starts at warn, `unqualified_macro` and
`error_text_matching` start at deny, so attributes can change them. Gate the
attribute on the library name, so builds that do not load the library do not see
an unknown lint:

```rust
#[cfg_attr(dylint_lib = "functional_iteration", expect(prefer_functional_iteration))]
fn keep_the_loop(items: &[u8]) {
    for item in items {
        let _ = item;
    }
}

#[cfg_attr(dylint_lib = "qualified_macros", allow(unqualified_macro))]
fn legacy() -> anyhow::Result<()> {
    bail!("context");
}
```

`expect` warns if that item no longer triggers the lint. `allow` does not. An
attribute applies to the item it sits on. A crate-level `#!` attribute applies
to the whole crate.

Once `DYLINT_RUSTFLAGS` has lowered `untyped_result_error` to warn or deny, the
same form works with `dylint_lib = "typed_errors"`.

Cargo warns about the unknown `dylint_lib` cfg by default. Declare it in
`Cargo.toml`:

```toml
[lints.rust.unexpected_cfgs]
level = "warn"
check-cfg = ["cfg(dylint_lib, values(any()))"]
```

In a workspace that shares lint config, put that table under
`[workspace.lints.rust.unexpected_cfgs]` and set `[lints] workspace = true` in
each package.
