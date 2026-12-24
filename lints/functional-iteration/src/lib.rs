#![feature(default_field_values, rustc_private)]

extern crate rustc_ast;
extern crate rustc_errors;

use std::ops::ControlFlow;

use rustc_ast::visit::{self, Visitor};
use rustc_ast::{Expr, ExprKind, Item};
use rustc_lint::{EarlyContext, EarlyLintPass, LintContext};

dylint_linting::declare_early_lint! {
    /// Prefer iterator and stream combinators to explicit iteration.
    /// Loops that await on each iteration are allowed.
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
        let (end, awaits) = match &expr.kind {
            ExprKind::ForLoop(for_loop) => (
                for_loop.iter.span.hi(),
                FindAwait.visit_block(&for_loop.body),
            ),
            ExprKind::While(condition, body, _) => (
                condition.span.hi(),
                match FindAwait.visit_expr(condition) {
                    ControlFlow::Continue(()) => FindAwait.visit_block(body),
                    found => found,
                },
            ),
            _ => return,
        };
        if awaits.is_break() {
            return;
        }
        cx.emit_span_lint(
            PREFER_FUNCTIONAL_ITERATION,
            expr.span.with_hi(end),
            rustc_errors::DiagDecorator(|diag| {
                diag.primary_message("prefer iterator or stream combinators to explicit iteration");
            }),
        );
    }
}

/// Stops at the first `.await` that runs in the visited code itself.
struct FindAwait;

impl<'a> Visitor<'a> for FindAwait {
    type Result = ControlFlow<()>;

    fn visit_expr(&mut self, expr: &'a Expr) -> Self::Result {
        match expr.kind {
            ExprKind::Await(..) => ControlFlow::Break(()),
            // These bodies run separately from the loop.
            ExprKind::Closure(..) | ExprKind::Gen(..) => ControlFlow::Continue(()),
            _ => visit::walk_expr(self, expr),
        }
    }

    fn visit_item(&mut self, _: &'a Item) -> Self::Result {
        ControlFlow::Continue(())
    }
}

#[test]
fn loops() {
    dylint_testing::ui::Test::src_base(env!("CARGO_CRATE_NAME"), "ui")
        .rustc_flags(["--edition=2024"])
        .run();
}
