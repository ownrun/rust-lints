#![feature(default_field_values, rustc_private)]

extern crate rustc_attr_ir;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

use std::ops::ControlFlow;

use rustc_attr_ir::lang_items::LangItem;
use rustc_hir::def::Res;
use rustc_hir::intravisit::{Visitor, walk_expr};
use rustc_hir::{
    BinOpKind, BindingMode, Expr, ExprKind, MatchSource, Mutability, Node, Pat, PatKind, QPath,
};
use rustc_infer::infer::TyCtxtInferExt as _;
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::{self, Ty, TypeVisitableExt as _};
use rustc_span::Symbol;
use rustc_trait_selection::infer::InferCtxtExt as _;

dylint_linting::declare_late_lint! {
    /// Reject decisions based on the text of an error.
    pub ERROR_TEXT_MATCHING,
    Deny,
    "code compares or searches the text of an error"
}

/// `str` methods that answer yes or no. Others, such as `strip_prefix`, also tidy text for display.
const MATCHERS: &[&str] = &[
    "contains",
    "ends_with",
    "eq_ignore_ascii_case",
    "starts_with",
];

/// Methods whose result still holds the text of the receiver.
const PASS_THROUGH: &[&str] = &[
    "as_ref",
    "as_str",
    "clone",
    "deref",
    "to_ascii_lowercase",
    "to_ascii_uppercase",
    "to_lowercase",
    "to_owned",
    "to_uppercase",
    "trim",
    "trim_end",
    "trim_start",
];

impl<'tcx> LateLintPass<'tcx> for ErrorTextMatching {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        // Tests may check the wording that people see.
        if cx.sess().is_test_crate() {
            return;
        }
        // Comparing two errors with each other only finds repeats.
        let matched = match expr.kind {
            ExprKind::MethodCall(method, text, [pattern], _) => {
                MATCHERS.contains(&method.ident.as_str())
                    && is_text(cx, text)
                    && is_error_text(cx, text)
                    && !is_error_text(cx, pattern)
            }
            ExprKind::Binary(op, left, right) => {
                matches!(op.node, BinOpKind::Eq | BinOpKind::Ne)
                    && is_error_text(cx, left) != is_error_text(cx, right)
            }
            ExprKind::Match(text, arms, MatchSource::Normal) => {
                arms.iter().any(|arm| has_literal(arm.pat))
                    && is_text(cx, text)
                    && is_error_text(cx, text)
            }
            ExprKind::Let(check) => {
                has_literal(check.pat) && is_text(cx, check.init) && is_error_text(cx, check.init)
            }
            _ => false,
        };
        if matched {
            // Rust hides lints that point into `matches!` itself.
            let span = match expr.kind {
                ExprKind::Match(text, ..) => text.span,
                _ => expr.span,
            };
            cx.emit_span_lint(
                ERROR_TEXT_MATCHING,
                span,
                rustc_errors::DiagDecorator(|diag| {
                    diag.primary_message("matching on the text of an error");
                    diag.help("match on the error's variant or kind, or downcast it");
                }),
            );
        }
    }
}

fn has_literal(pat: &Pat<'_>) -> bool {
    match pat.kind {
        PatKind::Expr(_) => true,
        PatKind::Or(pats) => pats.iter().any(has_literal),
        _ => false,
    }
}

fn is_text<'tcx>(cx: &LateContext<'tcx>, expr: &Expr<'tcx>) -> bool {
    let ty = cx.typeck_results().expr_ty(expr).peel_refs();
    ty.is_str()
        || ty
            .ty_adt_def()
            .is_some_and(|adt| cx.tcx.is_lang_item(adt.did(), LangItem::String))
}

/// Whether `expr` is the text of an error: `err.to_string()`, `format!("{err}")`, or an immutable
/// variable holding either.
fn is_error_text<'tcx>(cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) -> bool {
    if expr.span.from_expansion() {
        return is_format(cx, expr) && FindError { cx }.visit_expr(expr).is_break();
    }
    match expr.kind {
        ExprKind::AddrOf(_, _, inner)
        | ExprKind::Unary(_, inner)
        | ExprKind::DropTemps(inner)
        | ExprKind::Index(inner, ..) => is_error_text(cx, inner),
        ExprKind::MethodCall(method, receiver, [], _) => match method.ident.as_str() {
            "to_string" => is_error(cx, cx.typeck_results().expr_ty(receiver)),
            name => PASS_THROUGH.contains(&name) && is_error_text(cx, receiver),
        },
        ExprKind::Path(QPath::Resolved(None, path)) => {
            if let Res::Local(binding) = path.res
                && let Node::Pat(pat) = cx.tcx.hir_node(binding)
                && let PatKind::Binding(BindingMode(_, Mutability::Not), ..) = pat.kind
                && let Node::LetStmt(local) = cx.tcx.parent_hir_node(binding)
                && let Some(init) = local.init
            {
                is_error_text(cx, init)
            } else {
                false
            }
        }
        _ => false,
    }
}

fn is_format(cx: &LateContext<'_>, expr: &Expr<'_>) -> bool {
    expr.span.macro_backtrace().any(|call| {
        call.macro_def_id
            .is_some_and(|id| cx.tcx.item_name(id).as_str() == "format")
    })
}

/// Finds an error among the arguments of a `format!` call.
struct FindError<'a, 'tcx> {
    cx: &'a LateContext<'tcx>,
}

impl<'tcx> Visitor<'tcx> for FindError<'_, 'tcx> {
    type Result = ControlFlow<()>;

    fn visit_expr(&mut self, expr: &'tcx Expr<'tcx>) -> ControlFlow<()> {
        if is_error(self.cx, self.cx.typeck_results().expr_ty(expr)) {
            return ControlFlow::Break(());
        }
        // `format!("{}", err.code())` prints the code, not the error.
        let argument = !expr.span.from_expansion() && !matches!(expr.kind, ExprKind::AddrOf(..));
        if argument {
            ControlFlow::Continue(())
        } else {
            walk_expr(self, expr)
        }
    }
}

fn is_error<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    let ty = ty.peel_refs();
    if let Some(inner) = ty.boxed_ty() {
        return is_error(cx, inner);
    }
    // `anyhow::Error` does not implement `std::error::Error`.
    if let ty::Adt(adt, _) = ty.kind()
        && cx.tcx.crate_name(adt.did().krate).as_str() == "anyhow"
        && cx.tcx.item_name(adt.did()).as_str() == "Error"
    {
        return true;
    }
    let ty = cx.tcx.erase_and_anonymize_regions(ty);
    if ty.has_escaping_bound_vars() {
        return false;
    }
    let Some(error) = cx.tcx.get_diagnostic_item(Symbol::intern("Error")) else {
        return false;
    };
    let (infcx, param_env) = cx.tcx.infer_ctxt().build_with_typing_env(cx.typing_env());
    infcx
        .type_implements_trait(error, [ty], param_env)
        .must_apply_modulo_regions()
}

#[test]
fn matches() {
    dylint_testing::ui::Test::src_base(env!("CARGO_CRATE_NAME"), "ui")
        .rustc_flags(["--edition=2024"])
        .run();
}
