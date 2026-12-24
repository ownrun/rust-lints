#![feature(default_field_values, rustc_private)]

extern crate rustc_ast;
extern crate rustc_errors;

use rustc_ast::{Expr, ExprKind};
use rustc_lint::{EarlyContext, EarlyLintPass, LintContext};

dylint_linting::declare_early_lint! {
    /// Prefer iterator and stream combinators to explicit iteration.
    pub PREFER_FUNCTIONAL_ITERATION,
    Warn,
    "a for or while loop uses explicit iteration"
}

impl EarlyLintPass for PreferFunctionalIteration {
    fn check_expr(&mut self, cx: &EarlyContext<'_>, expr: &Expr) {
        if expr.span.from_expansion() {
            return;
        }
        // Before lowering, both while and while let have the same expression kind.
        let end = match &expr.kind {
            ExprKind::ForLoop(for_loop) => for_loop.iter.span.hi(),
            ExprKind::While(condition, ..) => condition.span.hi(),
            _ => return,
        };
        cx.emit_span_lint(
            PREFER_FUNCTIONAL_ITERATION,
            expr.span.with_hi(end),
            rustc_errors::DiagDecorator(|diag| {
                diag.primary_message("prefer iterator or stream combinators to explicit iteration");
            }),
        );
    }
}

#[test]
fn loops() {
    dylint_testing::ui::Test::src_base(env!("CARGO_CRATE_NAME"), "ui")
        .rustc_flags(["--edition=2024"])
        .run();
}
