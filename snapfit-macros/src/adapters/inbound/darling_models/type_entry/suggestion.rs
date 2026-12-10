//! Adapter: the type to write after `=` for a type a setting writes in
//! brackets right after its word. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;

use super::super::super::type_inspector::compact_type_tokens;
use super::Accepts;
use crate::domain::SuggestedType;

/// The one type the brackets hold, also before a trailing comma; the
/// types they list; the array they make in square brackets, such as
/// `[u8; 4]`; or none, when they hold no type the setting takes.
pub(super) fn suggested_type(tokens: &TokenStream, accepts: Accepts) -> SuggestedType {
    let types = Punctuated::<syn::Type, syn::Token![,]>::parse_terminated
        .parse2(tokens.clone())
        .unwrap_or_default();
    if !types.iter().all(accepts) {
        return SuggestedType::NoType;
    }
    let written: Vec<String> = types
        .iter()
        .map(ToTokens::to_token_stream)
        .map(compact_type_tokens)
        .collect();
    match written.as_slice() {
        [] => array(tokens, accepts),
        [one] => SuggestedType::One(one.clone()),
        _ => SuggestedType::Several(written.join(", ")),
    }
}

fn array(tokens: &TokenStream, accepts: Accepts) -> SuggestedType {
    match syn::parse2::<syn::Type>(quote!([#tokens])) {
        Ok(ty) if accepts(&ty) => SuggestedType::Array(compact_type_tokens(ty.to_token_stream())),
        _ => SuggestedType::NoType,
    }
}

#[cfg(test)]
mod tests;
