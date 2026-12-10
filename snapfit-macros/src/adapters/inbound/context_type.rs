//! Adapter: what a context's syn type says, as facts for a policy to check,
//! with the copy of it a policy compares.

use quote::quote;
use syn::ext::IdentExt;
use syn::visit::{self, Visit};

use super::type_inspector::{compact_type_tokens, names_self};
use crate::adapters::syntax::unwrapped;
use crate::domain::{
    BorrowedLifetimes, Borrowing, Context, DomainError, PlainReference, SelfMention, StrayLifetime,
    TypeName,
};

mod compared;
#[cfg(test)]
mod tests;

use compared::compared;

/// The context's outer reference, if it has one: how it borrows, the
/// lifetime it names, and the type it refers to, which is the context
/// itself when it is owned.
struct OuterReference<'a> {
    borrowing: Borrowing,
    lifetime: Option<StrayLifetime>,
    inner: &'a syn::Type,
}

/// The context `context = <ty>` declares, with every fact a policy checks.
pub(super) fn context_of(ty: &syn::Type) -> Result<Context<syn::Type>, DomainError> {
    let shown = TypeName::new(compact_type_tokens(quote!(#ty)))?;
    let outer = unwrapped(ty);
    let OuterReference {
        borrowing,
        lifetime: outer_lifetime,
        inner,
    } = match outer {
        syn::Type::Reference(reference) => OuterReference {
            borrowing: borrowing(reference),
            lifetime: reference.lifetime.as_ref().and_then(named),
            inner: reference.elem.as_ref(),
        },
        _ => OuterReference {
            borrowing: Borrowing::Owned,
            lifetime: None,
            inner: outer,
        },
    };
    let mut inner_strays = StrayLifetimes(Vec::new());
    inner_strays.visit_type(inner);
    let plain_reference = match outer {
        syn::Type::Reference(reference) => Some(plain_reference(reference, &inner_strays)?),
        _ => None,
    };
    let mut strays = StrayLifetimes(outer_lifetime.into_iter().collect());
    inner_strays
        .0
        .into_iter()
        .for_each(|stray| strays.keep(stray));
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
        plain_reference,
    ))
}

/// `reference` written as a plain `&` to what it borrows, keeping only a
/// `'static`, and whether what it borrows holds a lifetime that spelling
/// would leave undeclared.
fn plain_reference(
    reference: &syn::TypeReference,
    inner_strays: &StrayLifetimes,
) -> Result<PlainReference, DomainError> {
    let plain = syn::TypeReference {
        lifetime: reference.lifetime.clone().filter(is_static),
        mutability: None,
        ..reference.clone()
    };
    let reused = reference
        .lifetime
        .as_ref()
        .is_some_and(|outer| mentions(&reference.elem, outer));
    let borrowed_lifetimes = match inner_strays.0.is_empty() && !reused {
        true => BorrowedLifetimes::None,
        false => BorrowedLifetimes::Held,
    };
    Ok(PlainReference::new(
        TypeName::new(compact_type_tokens(quote!(#plain)))?,
        borrowed_lifetimes,
    ))
}

/// Whether `ty` names the named lifetime `lifetime` anywhere, `fn` and `Fn`
/// forms included, `'r#a` read as `'a`.
fn mentions(ty: &syn::Type, lifetime: &syn::Lifetime) -> bool {
    let mut found = Mentions {
        name: lifetime.ident.unraw(),
        found: false,
    };
    found.visit_type(ty);
    found.found && !is_static(lifetime) && lifetime.ident != "_"
}

struct Mentions {
    name: syn::Ident,
    found: bool,
}

impl<'ast> Visit<'ast> for Mentions {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        self.found |= lifetime.ident.unraw() == self.name;
    }
}

fn is_static(lifetime: &syn::Lifetime) -> bool {
    is_static_ident(&lifetime.ident)
}

fn is_static_ident(ident: &syn::Ident) -> bool {
    ident == "static"
}

fn borrowing(reference: &syn::TypeReference) -> Borrowing {
    let lifetime = reference.lifetime.as_ref().map(|lifetime| &lifetime.ident);
    match (&reference.mutability, lifetime) {
        (Some(_), _) => Borrowing::Exclusive,
        (None, Some(ident)) if is_static_ident(ident) => Borrowing::SharedStatic,
        (None, _) => Borrowing::Shared,
    }
}

/// A lifetime written with a name other than `'static`; on the outer
/// reference, `'_` is the reference's own.
fn named(lifetime: &syn::Lifetime) -> Option<StrayLifetime> {
    if is_static_ident(&lifetime.ident) || lifetime.ident == "_" {
        None
    } else {
        Some(StrayLifetime::Named(lifetime.to_string()))
    }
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
