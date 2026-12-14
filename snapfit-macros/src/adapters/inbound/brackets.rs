//! Adapter: the brackets syn read a list in, in the domain's words. Plays
//! the role of its parent.

use proc_macro2::TokenStream;
use syn::parse::ParseStream;
use syn::token;

use crate::domain::{Brackets, Enclosure};

/// The brackets `delimiter` stands for.
pub(super) fn enclosure(delimiter: &syn::MacroDelimiter) -> Enclosure {
    match delimiter {
        syn::MacroDelimiter::Paren(_) => Enclosure::Parentheses,
        syn::MacroDelimiter::Bracket(_) => Enclosure::Brackets(Brackets::Square),
        syn::MacroDelimiter::Brace(_) => Enclosure::Brackets(Brackets::Curly),
    }
}

/// What the list's parentheses hold, or the other brackets it is written in.
pub(super) fn list_in_parentheses(list: &syn::MetaList) -> Result<&TokenStream, Brackets> {
    match enclosure(&list.delimiter) {
        Enclosure::Parentheses => Ok(&list.tokens),
        Enclosure::Brackets(brackets) => Err(brackets),
    }
}

/// A value in brackets right after a setting's word, such as the
/// `(Postgres)` of `implementation(Postgres)`.
pub(super) struct BracketedValue {
    pub(super) enclosure: Enclosure,
    pub(super) tokens: TokenStream,
}

/// The value in brackets ahead, if one is, also when a `macro_rules!`
/// passed it inside an invisible group, which syn's peek and its bracket
/// macros see through.
pub(super) fn value_in_brackets(input: ParseStream<'_>) -> syn::Result<Option<BracketedValue>> {
    let inside;
    let enclosure = if input.peek(token::Paren) {
        syn::parenthesized!(inside in input);
        Enclosure::Parentheses
    } else if input.peek(token::Bracket) {
        syn::bracketed!(inside in input);
        Enclosure::Brackets(Brackets::Square)
    } else if input.peek(token::Brace) {
        syn::braced!(inside in input);
        Enclosure::Brackets(Brackets::Curly)
    } else {
        return Ok(None);
    };
    let tokens = inside.parse()?;
    Ok(Some(BracketedValue { enclosure, tokens }))
}

#[cfg(test)]
mod tests;
