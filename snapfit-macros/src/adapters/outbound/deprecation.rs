//! Adapter: what snapfit writes from a deprecated container or field, so
//! that only the user's own code that uses them warns: a hidden alias
//! through which its items name a deprecated container, the `deprecated` of
//! a deprecated field's getters, and the statements that write or read a
//! deprecated singleton or name such a getter, each under
//! `allow(deprecated)`.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;

use crate::adapters::syntax::{
    ContainerSyntax, FieldSyntax, Plan, deprecation_allows, is_deprecated, located_at,
};

#[cfg(test)]
mod tests;

/// The name the items snapfit writes give the container, such as in
/// `impl Shop`: its own, or, when it is deprecated, the hidden alias
/// `deprecated_alias` declares, whose use does not warn.
pub(super) fn container_name(container: &ContainerSyntax) -> syn::Ident {
    if deprecation_allows(&container.attrs).is_empty() {
        return container.ident.clone();
    }
    alias_ident(container)
}

/// `type __SnapfitShop = Shop;`, hidden and allowing `deprecated`, shown at
/// the container's name, for a deprecated container, under the condition
/// of a `cfg_attr` that deprecates it; nothing for any other.
pub(super) fn deprecated_alias(container: &ContainerSyntax) -> TokenStream {
    let allows = deprecation_allows(&container.attrs);
    if allows.is_empty() {
        return TokenStream::new();
    }
    let alias = alias_ident(container);
    let ident = &container.ident;
    let at_container = located_at(ident.span());
    quote_spanned! {at_container=>
        #(#[#allows])*
        #[doc(hidden)]
        type #alias = #ident;
    }
}

/// `__Snapfit<Container>`, shown at the container but with the macro's own
/// span, where rustc's naming lints do not look.
fn alias_ident(container: &ContainerSyntax) -> syn::Ident {
    format_ident!(
        "__Snapfit{}",
        container.ident.unraw(),
        span = located_at(container.ident.span())
    )
}

/// The allows of a statement that writes or reads the container's
/// singletons, one for each `deprecated` of the container and of the
/// fields, since a field of a deprecated container is deprecated with it.
fn field_allows<'a>(
    container: &ContainerSyntax,
    fields: impl IntoIterator<Item = &'a FieldSyntax>,
) -> TokenStream {
    let allows = deprecation_allows(&container.attrs).into_iter().chain(
        fields
            .into_iter()
            .flat_map(|field| deprecation_allows(&field.attrs)),
    );
    quote!(#(#[#allows])*)
}

/// `let _ = &self.config;`, under the allows of its field.
pub(super) fn stored(container: &ContainerSyntax, field: &FieldSyntax) -> TokenStream {
    let ident = &field.ident;
    let allows = field_allows(container, [field]);
    quote!(#allows let _ = &self.#ident;)
}

/// `let _ = Self::get_cart;`, under the allows of its transient, whose
/// `deprecated` the getter carries.
pub(super) fn named(getter: &syn::Ident, field: &FieldSyntax) -> TokenStream {
    let allows = deprecation_allows(&field.attrs);
    quote!(#(#[#allows])* let _ = Self::#getter;)
}

/// Each `deprecated` of a field, as written, which its getters carry.
pub(super) fn getter_deprecations(field: &FieldSyntax) -> TokenStream {
    let deprecations = field.attrs.iter().filter(|attr| is_deprecated(attr));
    quote!(#(#deprecations)*)
}

/// `Self { config: __snapfit_config, ... }`, assembled in a statement of its
/// own when the container or a singleton is deprecated, whose allow only
/// that statement holds, so that a deprecated function the user names in a
/// setting, built in the same function, still warns.
pub(super) fn assembled(plan: &Plan<'_>, field_inits: &[TokenStream]) -> TokenStream {
    let assembled = quote!(Self { #(#field_inits,)* });
    let allows = field_allows(plan.syntax, plan.singletons().map(|step| step.syntax));
    if allows.is_empty() {
        return assembled;
    }
    quote!({
        #allows
        let __snapfit_container = #assembled;
        __snapfit_container
    })
}

/// `self.config`, read in a statement of its own when the container or the
/// field is deprecated, whose allow only that statement holds.
pub(super) fn container_field(container: &ContainerSyntax, field: &FieldSyntax) -> TokenStream {
    let ident = &field.ident;
    let allows = field_allows(container, [field]);
    if allows.is_empty() {
        return quote!(self.#ident);
    }
    quote!((*{
        #allows
        let __snapfit_field = &self.#ident;
        __snapfit_field
    }))
}
