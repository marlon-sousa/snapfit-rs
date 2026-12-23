//! Adapter: the type of a transient's value where its getter and its
//! provider's `get` return it, with the borrows its `impl Trait` captures.

use std::borrow::Cow;

use quote::ToTokens;
use syn::token::Paren;
use syn::visit_mut::{self, VisitMut};

use crate::adapters::syntax::{FieldSyntax, located_at, located_name};
use crate::domain::{Capturing, Step};

#[cfg(test)]
mod tests;

/// The field's type, each `impl Trait` in it capturing as the step says.
pub(super) fn returned_type<'a>(step: &Step<&'a FieldSyntax>) -> Cow<'a, syn::Type> {
    let ty = &step.syntax.ty;
    match step.capturing {
        Capturing::ByEdition => Cow::Borrowed(ty),
        Capturing::EveryBorrow => {
            let mut ty = ty.clone();
            CapturingEveryBorrow.visit_type_mut(&mut ty);
            Cow::Owned(ty)
        }
    }
}

/// Starts and ends each `impl Trait` with a token at the macro's own span,
/// since rustc takes its capture rules from the edition of that span, which is
/// 2024 for snapfit-macros. One written where rustc refuses it keeps its span,
/// because rustc reports it once for every span its copies have.
struct CapturingEveryBorrow;

impl VisitMut for CapturingEveryBorrow {
    fn visit_type_impl_trait_mut(&mut self, opaque: &mut syn::TypeImplTrait) {
        visit_mut::visit_type_impl_trait_mut(self, opaque);
        opaque.impl_token.span = located_at(opaque.impl_token.span);
        opaque.bounds.pop_punct();
        if let Some(last) = opaque.bounds.last_mut() {
            end_located(last);
        }
    }

    fn visit_type_path_mut(&mut self, path: &mut syn::TypePath) {
        if let Some(last) = path.path.segments.last_mut() {
            self.visit_path_segment_mut(last);
        }
    }

    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        _: &mut syn::ParenthesizedGenericArguments,
    ) {
    }

    fn visit_type_bare_fn_mut(&mut self, _: &mut syn::TypeBareFn) {}

    fn visit_expr_mut(&mut self, _: &mut syn::Expr) {}
}

/// Puts a trait in parentheses instead of moving its span, because rustc
/// merges an error about its name only with one at the very same span, where
/// the factories trait writes it.
fn end_located(bound: &mut syn::TypeParamBound) {
    let Some(last) = bound.to_token_stream().into_iter().last() else {
        return;
    };
    let end = located_at(last.span());
    match bound {
        syn::TypeParamBound::Trait(named) => named.paren_token = Some(Paren(end)),
        syn::TypeParamBound::Lifetime(lifetime) => {
            lifetime.apostrophe = end;
            lifetime.ident = located_name(&lifetime.ident, last.span());
        }
        syn::TypeParamBound::PreciseCapture(capture) => capture.gt_token.span = end,
        _ => {}
    }
}
