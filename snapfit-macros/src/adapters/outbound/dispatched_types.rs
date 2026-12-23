//! Adapter: the alias of each type the container dispatches statically, and
//! its checks beside it.

mod alias;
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
    deprecation_allows, written_allows,
};
use crate::domain::DispatchedTypeFallback;
use alias::emit_alias;
use checks::emit_checks;

/// Each alias with its checks, where an implementation's `Self` names the
/// container, through its hidden alias when it is deprecated, each item under
/// the container's own allows.
pub(super) fn emit_dispatched_types(
    container: &ContainerSyntax,
    types: &[DispatchedTypeSyntax],
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    types
        .iter()
        .map(|planned| emit_checked(container, planned, vis, runtime))
        .collect()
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
    let mut allows = written_allows(&container.attrs);
    allows.extend(deprecation_allows(&container.attrs));
    types
        .iter()
        .map(|fallback| emit_fallback_alias(container, fallback, &allows, runtime))
        .collect()
}

fn emit_fallback_alias(
    container: &syn::ItemStruct,
    fallback: &DispatchedTypeFallbackSyntax,
    allows: &[syn::Meta],
    runtime: &syn::Path,
) -> TokenStream {
    let vis = &container.vis;
    let alias = match fallback {
        DispatchedTypeFallback::Planned(planned) => {
            emit_alias(planned, &container.ident, vis, runtime)
        }
        DispatchedTypeFallback::Unplanned(DispatchSyntax { name, .. }) => quote! {
            #vis type #name = ();
        },
    };
    let allows = attributes(allows);
    quote!(#allows #alias)
}

/// The alias takes the container's allows as tokens: `under_container_allows`
/// reads items through syn, which would lose the alias's empty generics.
fn emit_checked(
    container: &ContainerSyntax,
    planned: &DispatchedTypeSyntax,
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let named = container_name(container);
    let allows = attributes(&written_allows(&container.attrs));
    let alias = emit_alias(planned, &named, vis, runtime);
    let checks = container_self(emit_checks(container, planned, runtime), &named);
    let checks = under_container_allows(&container.attrs, checks);
    quote!(#allows #alias #checks)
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
