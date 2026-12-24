#![feature(default_field_values, rustc_private)]

extern crate rustc_attr_ir;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

use rustc_attr_ir::lang_items::LangItem;
use rustc_hir as hir;
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::{self, Ty};
use rustc_span::sym;

dylint_linting::declare_late_lint! {
    /// Reject string and unit error types in function return values.
    pub UNTYPED_RESULT_ERROR,
    Forbid,
    "a Result uses String, &str or () as its error type"
}

impl<'tcx> LateLintPass<'tcx> for UntypedResultError {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx hir::Item<'tcx>) {
        if let hir::ItemKind::Fn { sig, .. } = &item.kind {
            check(cx, item.owner_id, sig);
        }
    }

    fn check_impl_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx hir::ImplItem<'tcx>) {
        if let hir::ImplItemKind::Fn(sig, _) = &item.kind {
            check(cx, item.owner_id, sig);
        }
    }

    fn check_trait_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx hir::TraitItem<'tcx>) {
        if let hir::TraitItemKind::Fn(sig, _) = &item.kind {
            check(cx, item.owner_id, sig);
        }
    }
}

fn check<'tcx>(cx: &LateContext<'tcx>, owner: hir::OwnerId, sig: &hir::FnSig<'tcx>) {
    let hir::FnRetTy::Return(ret) = sig.decl.output else {
        return;
    };
    let tcx = cx.tcx;
    let output = tcx
        .fn_sig(owner)
        .instantiate_identity()
        .skip_norm_wip()
        .output();
    let output = tcx.instantiate_bound_regions_with_erased(output);
    // An async function's declared result is the output of its opaque future.
    let output = tcx.get_impl_future_output_ty(output).unwrap_or(output);
    // Resolve projections such as TryFrom::Error in this implementation.
    let output = tcx
        .try_normalize_erasing_regions(cx.typing_env(), ty::Unnormalized::new_wip(output))
        .unwrap_or(output);
    if let Some(error) = untyped_error(cx, output) {
        cx.emit_span_lint(
            UNTYPED_RESULT_ERROR,
            ret.span,
            rustc_errors::DiagDecorator(|diag| {
                diag.primary_message(format!(
                    "returning a Result with `{error}` as the error type"
                ));
                diag.help("return a typed error that preserves the cause of failure");
            }),
        );
    }
}

fn untyped_error<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let ty::Adt(def, args) = ty.kind() else {
        return None;
    };
    if cx.tcx.is_diagnostic_item(sym::Result, def.did()) {
        let error = args.type_at(1);
        if error.is_unit()
            || error
                .ty_adt_def()
                .is_some_and(|adt| cx.tcx.is_lang_item(adt.did(), LangItem::String))
            || matches!(error.kind(), ty::Ref(_, inner, _) if inner.is_str())
        {
            return Some(error);
        }
    } else if !cx.tcx.is_diagnostic_item(sym::Option, def.did()) {
        return None;
    }
    untyped_error(cx, args.type_at(0))
}

#[test]
fn signatures() {
    dylint_testing::ui::Test::src_base(env!("CARGO_CRATE_NAME"), "ui")
        .rustc_flags(["--edition=2024"])
        .run();
}
