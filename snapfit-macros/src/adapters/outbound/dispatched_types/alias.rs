//! Adapter: the alias of one type the container dispatches statically, which
//! names snapfit's dispatch types with each implementation. Plays the role of
//! its parent.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;

use super::{named_types, trait_name};
use crate::adapters::outbound::container_self::type_naming_container;
use crate::adapters::outbound::empty_generics::empty_generics;
use crate::adapters::outbound::user_allows::attributes;
use crate::adapters::syntax::{DispatchSyntax, DispatchedTypeSyntax, NamedType};
use crate::domain::Variant;

/// The alias of one dispatched type. It names the container for an
/// implementation's `Self` itself, since `container_self`, which reads items
/// through syn, would lose its empty generics. It keeps the allows of every
/// field that names one of its types; its checks name each type apart, under
/// the allows of its own field, and warn of one whose field allows nothing.
pub(super) fn emit_alias(
    planned: &DispatchedTypeSyntax,
    container: &syn::Ident,
    vis: &syn::Visibility,
    runtime: &syn::Path,
) -> TokenStream {
    let name = &planned.syntax.name;
    let doc = alias_doc(&planned.syntax);
    let allows = attributes(named_types(planned).flat_map(|named| &named.allows));
    let nested = nested(&planned.first, &planned.rest, container, runtime);
    let no_generics = empty_generics(name);
    // An implementation more private than the alias is reported at the user's
    // own items, not here.
    quote! {
        #[doc = #doc]
        #allows
        #[allow(private_interfaces)]
        #vis type #name #no_generics = #nested;
    }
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
    container: &syn::Ident,
    runtime: &syn::Path,
) -> TokenStream {
    let ty = type_naming_container(&first.syntax.ty, container);
    match rest.split_first() {
        None => quote!(#runtime::__private::Only<#ty>),
        Some((next, more)) => {
            let rest = nested(next, more, container, runtime);
            quote!(#runtime::__private::Either<#ty, #rest>)
        }
    }
}
