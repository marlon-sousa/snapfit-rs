//! Adapter: the alias of each type the container dispatches statically, and
//! its checks beside it.

mod checks;
mod dispatches;
#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;

use super::container_self::container_self;
use super::deprecation::container_name;
use super::user_allows::{attributes, under_container_allows};
use crate::adapters::syntax::{
    ContainerSyntax, DispatchSyntax, DispatchedTypeFallbackSyntax, DispatchedTypeSyntax, NamedType,
    deprecation_allows,
};
use crate::domain::{DispatchedTypeFallback, Variant};
use checks::emit_checks;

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
        .map(|planned| emit_checked(container, planned, vis, runtime))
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
    let aliases = under_container_allows(&container.attrs, quote!(#(#aliases)*));
    container_self(aliases, &container.ident)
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
    container: &ContainerSyntax,
    planned: &DispatchedTypeSyntax,
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let alias = emit_alias(planned, vis, runtime);
    let checks = emit_checks(container, planned, runtime);
    quote!(#alias #checks)
}

/// An implementation more private than the alias is reported at the user's
/// own items, not at the alias snapfit writes. The alias keeps the allows of
/// every field that names one of its types; its checks name each type apart,
/// under the allows of its own field, and warn of one whose field allows
/// nothing.
fn emit_alias(
    planned: &DispatchedTypeSyntax,
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let name = &planned.syntax.name;
    let doc = alias_doc(&planned.syntax);
    let allows = attributes(named_types(planned).flat_map(|named| &named.allows));
    let nested = nested(&planned.first, &planned.rest, runtime);
    quote! {
        #[doc = #doc]
        #allows
        #[allow(private_interfaces)]
        #vis type #name = #nested;
    }
}

/// Each implementation the dispatched type holds, in order.
fn named_types(planned: &DispatchedTypeSyntax) -> impl Iterator<Item = &NamedType> {
    std::iter::once(&planned.first)
        .chain(&planned.rest)
        .map(|variant| &variant.syntax)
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
    first: &Variant<NamedType>,
    rest: &[Variant<NamedType>],
    runtime: &syn::Path,
) -> TokenStream {
    let ty = &first.syntax.ty;
    match rest.split_first() {
        None => quote!(#runtime::__private::Only<#ty>),
        Some((next, more)) => {
            let rest = nested(next, more, runtime);
            quote!(#runtime::__private::Either<#ty, #rest>)
        }
    }
}
