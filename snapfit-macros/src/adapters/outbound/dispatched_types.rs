//! Adapter: the alias of each type the container dispatches statically, and
//! the checks that it and each of its implementations implement its trait,
//! and that each other spelling of an implementation names the same type.

mod dispatches;
#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use super::container_self::{container_self, path_naming_container};
use super::deprecation::container_name;
use super::spanned::spanned_runtime;
use crate::adapters::syntax::{
    ContainerSyntax, DispatchSyntax, DispatchedTypeFallbackSyntax, DispatchedTypeSyntax,
    deprecation_allows,
};
use crate::domain::{DispatchedTypeFallback, Respelling, Variant};
use dispatches::dispatches;

/// Each alias with its checks, where an implementation's `Self` names the
/// container, through its hidden alias when it is deprecated.
pub(super) fn emit_dispatched_types(
    container: &ContainerSyntax,
    types: &[DispatchedTypeSyntax],
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let named = container_name(container);
    let checked = types
        .iter()
        .map(|planned| emit_checked(&container.ident, &named, planned, vis, runtime))
        .collect();
    container_self(checked, &named)
}

/// Each alias alone, for a container that cannot be planned, so that its
/// struct, kept as written, still names the types: `()` stands for a type
/// that holds no implementation, which is refused on its own. `Self` names
/// the container there too, which has no hidden alias then, so each alias
/// allows `deprecated` when the container is deprecated, and a refused
/// container reports its mistakes alone.
pub(crate) fn emit_fallback_aliases(
    container: &syn::ItemStruct,
    types: &[DispatchedTypeFallbackSyntax],
    runtime: &syn::Path,
) -> TokenStream {
    let allows = deprecation_allows(&container.attrs);
    let aliases = types
        .iter()
        .map(|fallback| emit_fallback_alias(fallback, &allows, &container.vis, runtime));
    container_self(quote!(#(#aliases)*), &container.ident)
}

fn emit_fallback_alias(
    fallback: &DispatchedTypeFallbackSyntax,
    allows: &[syn::Meta],
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let alias = match fallback {
        DispatchedTypeFallback::Planned(planned) => emit_alias(planned, vis, runtime),
        DispatchedTypeFallback::Unplanned(DispatchSyntax { name, .. }) => quote! {
            #vis type #name = ();
        },
    };
    quote!(#(#[#allows])* #alias)
}

fn emit_checked(
    container: &syn::Ident,
    named: &syn::Ident,
    planned: &DispatchedTypeSyntax,
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let alias = emit_alias(planned, vis, runtime);
    let checks = emit_checks(container, named, planned, runtime);
    quote!(#alias #checks)
}

/// An implementation more private than the alias is reported at the user's
/// own items, not at the alias snapfit writes.
fn emit_alias(
    planned: &DispatchedTypeSyntax,
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let name = &planned.syntax.name;
    let doc = alias_doc(&planned.syntax);
    let nested = nested(&planned.first, &planned.rest, runtime);
    quote! {
        #[doc = #doc]
        #[allow(private_interfaces)]
        #vis type #name = #nested;
    }
}

/// The trait by its last segment, as a reader of the container's module
/// knows it.
pub(super) fn trait_name(trait_path: &syn::Path) -> String {
    trait_path
        .segments
        .last()
        .map(|segment| segment.ident.unraw())
        .map_or_else(String::new, |ident| ident.to_string())
}

fn alias_doc(DispatchSyntax { trait_path, name }: &DispatchSyntax) -> String {
    let trait_name = trait_name(trait_path);
    format!(
        "One of the implementations of `{trait_name}` that the container dispatches statically; `{}::of(value)` wraps one.",
        name.unraw()
    )
}

/// `Either<First, Either<Second, Only<Last>>>`.
fn nested(
    first: &Variant<syn::Type>,
    rest: &[Variant<syn::Type>],
    runtime: &syn::Path,
) -> TokenStream {
    let ty = &first.syntax;
    match rest.split_first() {
        None => quote!(#runtime::__private::Only<#ty>),
        Some((next, more)) => {
            let rest = nested(next, more, runtime);
            quote!(#runtime::__private::Either<#ty, #rest>)
        }
    }
}

/// The dispatched type implements the trait, which snapfit's words report
/// at the trait in `static_dispatch_for`, and so does each implementation,
/// which rustc reports at the type where a field or a list names it. Each other spelling
/// of an implementation must be the type it holds; when it is not, snapfit's
/// own message reports it there. The trait's arguments are written into
/// items of snapfit's own in the checks, where `Self` would not name the
/// container, so each `Self` in them names it before.
fn emit_checks(
    container: &syn::Ident,
    named: &syn::Ident,
    planned: &DispatchedTypeSyntax,
    runtime: &syn::Path,
) -> TokenStream {
    let syntax = DispatchSyntax {
        trait_path: path_naming_container(&planned.syntax.trait_path, named),
        name: planned.syntax.name.clone(),
    };
    let DispatchSyntax { trait_path, name } = &syntax;
    let dispatched = format_ident!("{}", name, span = trait_path.span());
    let implementations = std::iter::once(&planned.first)
        .chain(&planned.rest)
        .map(|variant| &variant.syntax)
        .map(implements);
    let respellings = planned
        .respelled
        .iter()
        .map(|respelling| same_type(respelling, runtime));
    let dispatches = dispatches(container, &syntax, &dispatched);
    quote! {
        const _: () = {
            #dispatches
            fn __snapfit_implements<__SnapfitDispatched: ?::core::marker::Sized + #trait_path>() {}
            #(#implementations)*
            #(#respellings)*
        };
    }
}

/// The check of one implementation, spanned at the type that names it.
fn implements(ty: &syn::Type) -> TokenStream {
    quote_spanned!(ty.span()=> let _ = __snapfit_implements::<#ty>;)
}

/// The check of one other spelling, spanned at it.
fn same_type(respelling: &Respelling<syn::Type>, runtime: &syn::Path) -> TokenStream {
    let Respelling { kept, written } = respelling;
    let runtime = spanned_runtime(runtime, written.span());
    quote_spanned!(written.span()=> let _ = #runtime::__private::same_type::<#written, #kept>;)
}
