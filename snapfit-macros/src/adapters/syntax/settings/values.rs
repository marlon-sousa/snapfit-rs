//! Adapter: a list of values that is no list of types, such as the
//! `a < b, c > d` of a tuple refused as a type. Plays the role of its
//! parent.

use proc_macro2::TokenStream;
use syn::Token;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::{reads_to_its_end, value};

/// The entries of `tokens`, two or more, each read by syn as a type, or,
/// if it is none, as an expression, up to its comma, as `Foo<u8>` and
/// `|x| x` are, or empty, as between the commas of `a,, b`, when
/// `tokens` are no list of types; nothing when they are, when an entry
/// reads as neither, as a field such as `a: u8` does, or when there is
/// one entry.
pub(crate) fn values_listed(tokens: &TokenStream) -> Option<Punctuated<TokenStream, Token![,]>> {
    let types = Punctuated::<syn::Type, Token![,]>::parse_terminated.parse2(tokens.clone());
    let parser = Punctuated::<TokenStream, Token![,]>::parse_terminated_with;
    let values = (|input: ParseStream<'_>| parser(input, read_entry))
        .parse2(tokens.clone())
        .ok()?;
    (types.is_err() && values.len() > 1).then_some(values)
}

/// One entry, as syn reads it up to the next comma, nothing for an empty
/// one, as between the commas of `a,, b`, or an error.
fn read_entry(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    if input.is_empty() || input.peek(Token![,]) {
        Ok(TokenStream::new())
    } else if reads_to_its_end(input, value) {
        value(input)
    } else {
        Err(input.error("no type or value up to the next comma"))
    }
}
