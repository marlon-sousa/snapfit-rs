//! Adapter: what a context's syn type says, as facts for a policy to check,
//! and the copy of it a policy compares.

use proc_macro2::{TokenStream, TokenTree};
use quote::quote;
use syn::visit::{self, Visit};

use super::type_inspector::compact_type_tokens;
use crate::adapters::syntax::unwrapped;
use crate::domain::{
    Borrowing, Context, DomainError, Naming, SelfMention, StrayLifetime, TypeName,
};

#[cfg(test)]
mod tests;

/// The context `context = <ty>` declares, with every fact a policy checks.
pub(super) fn context_of(ty: &syn::Type) -> Result<Context<syn::Type>, DomainError> {
    let shown = TypeName::new(compact_type_tokens(quote!(#ty)))?;
    let outer = unwrapped(ty);
    let (borrowing, outer_lifetime, inner) = match outer {
        syn::Type::Reference(reference) => (
            borrowing(reference),
            reference.lifetime.as_ref().and_then(stray),
            reference.elem.as_ref(),
        ),
        _ => (Borrowing::Owned, None, outer),
    };
    let mut strays = StrayLifetimes(outer_lifetime.into_iter().collect());
    strays.visit_type(inner);
    Ok(Context::new(
        compared(ty),
        shown,
        borrowing,
        strays.0,
        self_mention(quote!(#ty)),
        naming(ty),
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

/// A written lifetime snapfit cannot declare: any but `'static` and `'_`,
/// which is the outer reference's own.
fn stray(lifetime: &syn::Lifetime) -> Option<StrayLifetime> {
    (lifetime.ident != "static" && lifetime.ident != "_")
        .then(|| StrayLifetime::Named(lifetime.to_string()))
}

/// The lifetimes inside a context's outer reference, or inside an owned
/// context, every one of which but `'static` is stray, outside `fn` types
/// and the `Fn`, `FnMut` and `FnOnce` forms, whose lifetimes are their own.
struct StrayLifetimes(Vec<StrayLifetime>);

impl<'ast> Visit<'ast> for StrayLifetimes {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        if lifetime.ident == "_" {
            self.0.push(StrayLifetime::Placeholder);
        } else {
            self.0.extend(stray(lifetime));
        }
    }

    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        if reference.lifetime.is_none() {
            self.0.push(StrayLifetime::LeftOut);
        }
        visit::visit_type_reference(self, reference);
    }

    fn visit_type_bare_fn(&mut self, _: &'ast syn::TypeBareFn) {}

    fn visit_parenthesized_generic_arguments(
        &mut self,
        _: &'ast syn::ParenthesizedGenericArguments,
    ) {
    }
}

/// Whether `impl Trait` or `_` anywhere in the type leaves a type for the
/// compiler to infer, which a lifetime written `'_` does not.
fn naming(ty: &syn::Type) -> Naming {
    let mut inferred = Inferred(Naming::Nameable);
    inferred.visit_type(ty);
    inferred.0
}

struct Inferred(Naming);

impl<'ast> Visit<'ast> for Inferred {
    fn visit_type_impl_trait(&mut self, _: &'ast syn::TypeImplTrait) {
        self.0 = Naming::Inferred;
    }

    fn visit_type_infer(&mut self, _: &'ast syn::TypeInfer) {
        self.0 = Naming::Inferred;
    }
}

fn self_mention(tokens: TokenStream) -> SelfMention {
    match tokens.into_iter().any(names_self) {
        true => SelfMention::Present,
        false => SelfMention::Absent,
    }
}

fn names_self(tree: TokenTree) -> bool {
    match tree {
        TokenTree::Ident(word) => word == "Self",
        TokenTree::Group(group) => group.stream().into_iter().any(names_self),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    }
}

/// The type as a policy compares it: with every group a `macro_rules!`
/// puts around a `$t:ty` removed, and a `'_` on a reference read as left out.
fn compared(ty: &syn::Type) -> syn::Type {
    match ungrouped(ty) {
        syn::Type::Reference(reference) => syn::Type::Reference(syn::TypeReference {
            lifetime: reference
                .lifetime
                .clone()
                .filter(|lifetime| lifetime.ident != "_"),
            elem: Box::new(compared(&reference.elem)),
            ..reference.clone()
        }),
        syn::Type::Path(path) => syn::Type::Path(compared_path(path)),
        syn::Type::Slice(slice) => syn::Type::Slice(syn::TypeSlice {
            elem: Box::new(compared(&slice.elem)),
            ..slice.clone()
        }),
        syn::Type::Array(array) => syn::Type::Array(syn::TypeArray {
            elem: Box::new(compared(&array.elem)),
            ..array.clone()
        }),
        syn::Type::Ptr(pointer) => syn::Type::Ptr(syn::TypePtr {
            elem: Box::new(compared(&pointer.elem)),
            ..pointer.clone()
        }),
        syn::Type::Tuple(tuple) => syn::Type::Tuple(syn::TypeTuple {
            elems: tuple.elems.iter().map(compared).collect(),
            ..tuple.clone()
        }),
        syn::Type::Paren(paren) => syn::Type::Paren(syn::TypeParen {
            elem: Box::new(compared(&paren.elem)),
            ..paren.clone()
        }),
        other => other.clone(),
    }
}

fn compared_path(path: &syn::TypePath) -> syn::TypePath {
    let mut path = path.clone();
    path.path
        .segments
        .iter_mut()
        .for_each(compare_segment_arguments);
    path
}

fn compare_segment_arguments(segment: &mut syn::PathSegment) {
    if let syn::PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
        arguments.args.iter_mut().for_each(compare_argument);
    }
}

fn compare_argument(argument: &mut syn::GenericArgument) {
    if let syn::GenericArgument::Type(ty) = argument {
        *ty = compared(ty);
    }
}

/// The type inside every group a `macro_rules!` puts around a `$t:ty`.
fn ungrouped(ty: &syn::Type) -> &syn::Type {
    match ty {
        syn::Type::Group(group) => ungrouped(&group.elem),
        _ => ty,
    }
}
