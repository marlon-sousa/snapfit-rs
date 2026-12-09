//! Adapter: the `cfg` and `cfg_attr` attributes that decide whether an item
//! exists. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::ToTokens;
use strum::EnumString;
use syn::ext::IdentExt;
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;
use syn::{Token, parse_quote};

use super::attributes::ident_word;

/// The attributes that can decide whether their item exists.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
enum ConditionalAttribute {
    Cfg,
    CfgAttr,
}

/// `#[cfg(...)]`, or a `#[cfg_attr(...)]` that can write one; a `cfg_attr`
/// that writes only other attributes, such as `doc`, leaves the item in
/// every build.
pub(crate) fn is_conditional(attr: &syn::Attribute) -> bool {
    conditional_part(&attr.meta).is_some()
}

/// `#[cfg(...)]` or `#[cfg_attr(...)]`, whatever it writes.
pub(crate) fn is_cfg_or_cfg_attr(attr: &syn::Attribute) -> bool {
    conditional_word(attr.path()).is_some()
}

/// The word of a conditional attribute, written plain or raw, as `r#cfg`,
/// which rustc reads as `cfg`.
fn conditional_word(path: &syn::Path) -> Option<ConditionalAttribute> {
    ident_word(&path.get_ident()?.unraw())
}

/// What of an attribute decides whether its item exists, which a forwarding
/// item keeps so that it exists exactly when the trait's own item does: a
/// `cfg` whole, and a `cfg_attr` with only the `cfg` and `cfg_attr` it
/// writes, since another attribute, such as `deprecated`, may not be written
/// on an item of an impl. A `cfg` that a `macro_rules!` passes as `$m:meta`
/// is read through the group the macro wraps around it.
pub(crate) fn conditional_part(meta: &syn::Meta) -> Option<syn::Meta> {
    match conditional_word(meta.path())? {
        ConditionalAttribute::Cfg => Some(meta.clone()),
        ConditionalAttribute::CfgAttr => conditional_cfg_attr(meta),
    }
}

/// The `cfg` and `cfg_attr` a `cfg_attr` writes, under its condition.
fn conditional_cfg_attr(meta: &syn::Meta) -> Option<syn::Meta> {
    let syn::Meta::List(list) = meta else {
        return None;
    };
    let Ok((condition, written)) = list.parse_args_with(cfg_attr_arguments) else {
        // rustc reports a cfg_attr it cannot read; until then, it may remove the item.
        return Some(meta.clone());
    };
    let kept: Vec<_> = written.iter().filter_map(conditional_part).collect();
    if kept.is_empty() {
        return None;
    }
    Some(parse_quote!(cfg_attr(#condition, #(#kept),*)))
}

/// A `cfg_attr`'s condition, which may be `true` or `false` as well as a
/// predicate, then the attributes it writes.
fn cfg_attr_arguments(input: ParseStream) -> syn::Result<(TokenStream, Vec<syn::Meta>)> {
    let condition = if input.peek(syn::LitBool) {
        input.parse::<syn::LitBool>()?.into_token_stream()
    } else {
        input.parse::<syn::Meta>()?.into_token_stream()
    };
    input.parse::<Token![,]>()?;
    let written = Punctuated::<syn::Meta, Token![,]>::parse_terminated(input)?;
    Ok((condition, written.into_iter().collect()))
}
