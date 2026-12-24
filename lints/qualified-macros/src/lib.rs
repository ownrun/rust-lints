#![feature(default_field_values, rustc_private)]

extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_span;

use std::collections::HashSet;

use rustc_errors::Applicability;
use rustc_hir::Expr;
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_span::{BytePos, ExpnKind, Span};

dylint_linting::impl_late_lint! {
    /// Require the macros listed in `dylint.toml` to be called by full path.
    pub UNQUALIFIED_MACRO,
    Deny,
    "a configured macro is called without its full path",
    UnqualifiedMacro::new()
}

#[derive(Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    /// Paths written as `crate::name`, where `crate` defines the macro.
    macros: HashSet<String>,
}

struct UnqualifiedMacro {
    config: Config,
    /// One call expands to many expressions, so remember the calls already checked.
    checked: HashSet<Span>,
}

impl UnqualifiedMacro {
    fn new() -> Self {
        Self {
            config: dylint_linting::config_or_default(env!("CARGO_PKG_NAME")),
            checked: HashSet::new(),
        }
    }
}

impl<'tcx> LateLintPass<'tcx> for UnqualifiedMacro {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if self.config.macros.is_empty() {
            return;
        }
        expr.span.macro_backtrace().for_each(|call| {
            // Skip calls written inside another macro's definition.
            if call.call_site.from_expansion() || !self.checked.insert(call.call_site) {
                return;
            }
            let (ExpnKind::Macro(_, written), Some(def_id)) = (call.kind, call.macro_def_id) else {
                return;
            };
            let path = format!(
                "{}::{}",
                cx.tcx.crate_name(def_id.krate),
                cx.tcx.item_name(def_id)
            );
            let written = written.as_str();
            if !self.config.macros.contains(&path) || written.trim_start_matches("::") == path {
                return;
            }
            let start = call.call_site.lo();
            let name = call
                .call_site
                .with_hi(start + BytePos(written.len() as u32));
            cx.emit_span_lint(
                UNQUALIFIED_MACRO,
                name,
                rustc_errors::DiagDecorator(|diag| {
                    diag.primary_message(format!("`{written}!` is called without its full path"));
                    diag.span_suggestion(
                        name,
                        "use the full path",
                        path,
                        Applicability::MachineApplicable,
                    );
                }),
            );
        });
    }
}

#[test]
fn calls() {
    dylint_testing::ui::Test::src_base(env!("CARGO_CRATE_NAME"), "ui")
        .rustc_flags(["--edition=2024"])
        .dylint_toml("qualified_macros.macros = [\"std::println\"]")
        .run();
}
