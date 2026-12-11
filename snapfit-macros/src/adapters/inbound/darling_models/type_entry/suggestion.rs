//! Adapter: the type to write after `=` for a type a setting writes in
//! brackets right after its word. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;

use super::super::super::type_inspector::compact_type_tokens;
use super::Accepts;
use crate::adapters::syntax::unwrapped;
use crate::domain::SuggestedType;

/// The one type the brackets hold, also before a trailing comma; the
/// types they list; the array they make in square brackets, or hold,
/// such as `[u8; 4]`; or none, when they hold no type the setting takes.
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
    match (
        written.as_slice(),
        types.first().is_some_and(is_an_array_type),
    ) {
        ([], _) => array(tokens, accepts),
        ([one], true) => SuggestedType::Array(one.clone()),
        ([one], false) => SuggestedType::One(one.clone()),
        (_, _) => SuggestedType::Several(written.join(", ")),
    }
}

/// Whether `ty` is an array type, also inside a `macro_rules!` group or
/// parentheses.
fn is_an_array_type(ty: &syn::Type) -> bool {
    matches!(unwrapped(ty), syn::Type::Array(_))
}

fn array(tokens: &TokenStream, accepts: Accepts) -> SuggestedType {
    match syn::parse2::<syn::Type>(quote!([#tokens])) {
        Ok(ty) if accepts(&ty) => SuggestedType::Array(compact_type_tokens(ty.to_token_stream())),
        _ => SuggestedType::NoType,
    }
}

#[cfg(test)]
mod tests;
