//! Adapter: what a context's syn type says, as facts for a policy to check,
//! with the copy of it a policy compares.

use quote::quote;
use syn::visit::{self, Visit};

use super::type_inspector::{compact_type_tokens, names_self};
use crate::adapters::syntax::unwrapped;
use crate::domain::{Borrowing, Context, DomainError, SelfMention, StrayLifetime, TypeName};

mod compared;
#[cfg(test)]
mod tests;

use compared::compared;

/// The context `context = <ty>` declares, with every fact a policy checks.
pub(super) fn context_of(ty: &syn::Type) -> Result<Context<syn::Type>, DomainError> {
    let shown = TypeName::new(compact_type_tokens(quote!(#ty)))?;
    let outer = unwrapped(ty);
    let (borrowing, outer_lifetime, inner) = match outer {
        syn::Type::Reference(reference) => (
            borrowing(reference),
            reference.lifetime.as_ref().and_then(named),
            reference.elem.as_ref(),
        ),
        _ => (Borrowing::Owned, None, outer),
    };
    let mut strays = StrayLifetimes(outer_lifetime.into_iter().collect());
    strays.visit_type(inner);
    let self_mention = match names_self(quote!(#ty)) {
        true => SelfMention::Present,
        false => SelfMention::Absent,
    };
    Ok(Context::new(
        compared(ty),
        shown,
        borrowing,
        strays.0,
        self_mention,
    ))
}

fn borrowing(reference: &syn::TypeReference) -> Borrowing {
    let lifetime = reference.lifetime.as_ref().map(|lifetime| &lifetime.ident);
    match (&reference.mutability, lifetime) {
        (Some(_), _) => Borrowing::Exclusive,
        (None, Some(ident)) if ident == "static" => Borrowing::SharedStatic,
        (None, _) => Borrowing::Shared,
    }
}

/// A lifetime written with a name other than `'static`; on the outer
/// reference, `'_` is the reference's own.
fn named(lifetime: &syn::Lifetime) -> Option<StrayLifetime> {
    (lifetime.ident != "static" && lifetime.ident != "_")
        .then(|| StrayLifetime::Named(lifetime.to_string()))
}

/// The lifetimes written or left out inside a context's outer reference, or
/// anywhere in an owned context, other than `'static`, outside `fn` types
/// and the `Fn`, `FnMut` and `FnOnce` forms, whose lifetimes, and the
/// `for<'a>` that binds them, are their own. Each is kept once, in the
/// order first met.
struct StrayLifetimes(Vec<StrayLifetime>);

impl StrayLifetimes {
    fn keep(&mut self, stray: StrayLifetime) {
        if !self.0.contains(&stray) {
            self.0.push(stray);
        }
    }
}

impl<'ast> Visit<'ast> for StrayLifetimes {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        if lifetime.ident == "_" {
            self.keep(StrayLifetime::Placeholder);
        } else if let Some(stray) = named(lifetime) {
            self.keep(stray);
        }
    }

    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        if reference.lifetime.is_none() {
            self.keep(StrayLifetime::LeftOut);
        }
        visit::visit_type_reference(self, reference);
    }

    fn visit_type_bare_fn(&mut self, _: &'ast syn::TypeBareFn) {}

    fn visit_parenthesized_generic_arguments(
        &mut self,
        _: &'ast syn::ParenthesizedGenericArguments,
    ) {
    }

    fn visit_bound_lifetimes(&mut self, _: &'ast syn::BoundLifetimes) {}
}
