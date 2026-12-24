#![feature(default_field_values, rustc_private)]

extern crate rustc_attr_ir;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

use rustc_attr_ir::lang_items::LangItem;
use rustc_hir as hir;
use rustc_hir::def_id::DefId;
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::{self, Ty};
use rustc_span::{Span, sym};

dylint_linting::declare_late_lint! {
    /// Reject string and unit error types in function return values.
    pub UNTYPED_RESULT_ERROR,
    Forbid,
    "a Result uses String, &str or () as its error type"
}

impl<'tcx> LateLintPass<'tcx> for UntypedResultError {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx hir::Item<'tcx>) {
        if let hir::ItemKind::Fn { sig, .. } = &item.kind {
            check(cx, item.owner_id, sig, None);
        }
    }

    fn check_impl_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx hir::ImplItem<'tcx>) {
        if let hir::ImplItemKind::Fn(sig, _) = &item.kind {
            let trait_item = cx
                .tcx
                .associated_item(item.owner_id.def_id)
                .trait_item_def_id();
            check(cx, item.owner_id, sig, trait_item);
        }
    }

    fn check_trait_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx hir::TraitItem<'tcx>) {
        if let hir::TraitItemKind::Fn(sig, _) = &item.kind {
            check(cx, item.owner_id, sig, None);
        }
    }
}

fn check<'tcx>(
    cx: &LateContext<'tcx>,
    owner: hir::OwnerId,
    sig: &hir::FnSig<'tcx>,
    trait_item: Option<DefId>,
) {
    let hir::FnRetTy::Return(ret) = sig.decl.output else {
        return;
    };
    let tcx = cx.tcx;
    let output = fn_output(tcx, owner.to_def_id(), cx.typing_env());
    let trait_output = trait_item.map(|def_id| {
        let typing_env = ty::TypingEnv::non_body_analysis(tcx, def_id);
        let output = fn_output(tcx, def_id, typing_env);
        associated_future_output(tcx, output, typing_env).unwrap_or(output)
    });
    if let Some(error) = untyped_error(cx, output, trait_output) {
        cx.emit_span_lint(
            UNTYPED_RESULT_ERROR,
            boxed_output_span(cx, ret).unwrap_or(ret.span),
            rustc_errors::DiagDecorator(|diag| {
                diag.primary_message(format!(
                    "returning a Result with `{error}` as the error type"
                ));
                diag.help("return a typed error that preserves the cause of failure");
            }),
        );
    }
}

fn fn_output<'tcx>(
    tcx: ty::TyCtxt<'tcx>,
    def_id: DefId,
    typing_env: ty::TypingEnv<'tcx>,
) -> Ty<'tcx> {
    let output = tcx
        .fn_sig(def_id)
        .instantiate_identity()
        .skip_norm_wip()
        .output();
    let output = tcx.instantiate_bound_regions_with_erased(output);
    // An async function's declared result is the output of its opaque future.
    let output = tcx.get_impl_future_output_ty(output).unwrap_or(output);
    // Resolve projections such as TryFrom::Error in this implementation.
    let output = tcx
        .try_normalize_erasing_regions(typing_env, ty::Unnormalized::new_wip(output))
        .unwrap_or(output);
    boxed_future_output(tcx, output).unwrap_or(output)
}

/// The output of a `Box<dyn Future>`, pinned or not.
fn boxed_future_output<'tcx>(tcx: ty::TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    let ty::Dynamic(bounds, ..) = ty.pinned_ty().unwrap_or(ty).boxed_ty()?.kind() else {
        return None;
    };
    let output = bounds
        .projection_bounds()
        .find(|bound| tcx.is_lang_item(bound.item_def_id(), LangItem::FutureOutput))?;
    tcx.instantiate_bound_regions_with_erased(output)
        .term
        .as_type()
}

/// Where the source names the output of a boxed future. `#[async_trait]` generates the box around
/// a type the user wrote, and rustc drops lints that point at another crate's macro.
fn boxed_output_span<'tcx>(cx: &LateContext<'tcx>, mut ty: &hir::Ty<'tcx>) -> Option<Span> {
    while let hir::TyKind::Path(hir::QPath::Resolved(_, path)) = ty.kind {
        let def_id = path.res.opt_def_id()?;
        if !cx.tcx.is_lang_item(def_id, LangItem::Pin)
            && !cx.tcx.is_lang_item(def_id, LangItem::OwnedBox)
        {
            return None;
        }
        ty = path
            .segments
            .last()?
            .args()
            .args
            .iter()
            .find_map(|arg| match arg {
                hir::GenericArg::Type(ty) => Some(ty.as_unambig_ty()),
                _ => None,
            })?;
    }
    let hir::TyKind::TraitObject(bounds, _) = ty.kind else {
        return None;
    };
    bounds
        .iter()
        .filter_map(|bound| bound.trait_ref.path.segments.last())
        .flat_map(|segment| segment.args().constraints)
        .find(|constraint| constraint.ident.name == sym::Output)?
        .ty()
        .map(|output| output.span)
}

/// The output a trait requires of an associated future, as in `type Future: Future<Output = T>`.
fn associated_future_output<'tcx>(
    tcx: ty::TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    typing_env: ty::TypingEnv<'tcx>,
) -> Option<Ty<'tcx>> {
    let ty::Alias(..) = ty.kind() else {
        return None;
    };
    let future_output = tcx.lang_items().future_output()?;
    let output = Ty::new_projection(tcx, ty::IsRigid::No, future_output, [ty]);
    tcx.try_normalize_erasing_regions(typing_env, ty::Unnormalized::new_wip(output))
        .ok()
}

fn untyped_error<'tcx>(
    cx: &LateContext<'tcx>,
    ty: Ty<'tcx>,
    trait_ty: Option<Ty<'tcx>>,
) -> Option<Ty<'tcx>> {
    let ty::Adt(def, args) = ty.kind() else {
        return None;
    };
    if cx.tcx.is_diagnostic_item(sym::Result, def.did()) {
        let trait_result = trait_ty.and_then(|ty| match ty.kind() {
            ty::Adt(trait_def, trait_args)
                if cx.tcx.is_diagnostic_item(sym::Result, trait_def.did()) =>
            {
                Some(trait_args)
            }
            _ => None,
        });
        let error = args.type_at(1);
        let forced_by_trait =
            trait_result.is_some_and(|trait_args| is_untyped_error(cx, trait_args.type_at(1)));
        if !forced_by_trait && is_untyped_error(cx, error) {
            return Some(error);
        }
        return untyped_error(
            cx,
            args.type_at(0),
            trait_result.map(|trait_args| trait_args.type_at(0)),
        );
    }
    if cx.tcx.is_diagnostic_item(sym::Option, def.did()) {
        let trait_inner = trait_ty.and_then(|ty| match ty.kind() {
            ty::Adt(trait_def, trait_args)
                if cx.tcx.is_diagnostic_item(sym::Option, trait_def.did()) =>
            {
                Some(trait_args.type_at(0))
            }
            _ => None,
        });
        return untyped_error(cx, args.type_at(0), trait_inner);
    }
    None
}

fn is_untyped_error<'tcx>(cx: &LateContext<'tcx>, error: Ty<'tcx>) -> bool {
    error.is_unit()
        || error
            .ty_adt_def()
            .is_some_and(|adt| cx.tcx.is_lang_item(adt.did(), LangItem::String))
        || matches!(error.kind(), ty::Ref(_, inner, _) if inner.is_str())
}

#[test]
fn signatures() {
    dylint_testing::ui::Test::src_base(env!("CARGO_CRATE_NAME"), "ui")
        .rustc_flags(["--edition=2024"])
        .run();
}

#[test]
fn async_trait() {
    dylint_testing::ui::Test::example(env!("CARGO_PKG_NAME"), "async_trait").run();
}
