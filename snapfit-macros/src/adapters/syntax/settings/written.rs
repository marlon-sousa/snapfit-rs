//! Adapter: what syn reads, as the tokens the user wrote it with. Plays
//! the role of its parent.

use proc_macro2::TokenStream;
use syn::buffer::Cursor;
use syn::parse::{Parse, ParseStream};

/// What syn reads as a `T`, as the tokens it was written with rather than
/// as syn prints it, which would move the lifetimes among generic
/// arguments first.
pub(super) fn as_written<T: Parse>(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    let start = input.cursor();
    input.parse::<T>()?;
    Ok(tokens_between(start, input.cursor()))
}

/// The token trees from `start` up to, not including, `end`, both at the
/// same level: an `end` inside an invisible group that `start` is outside
/// of, as a read stopping inside a `macro_rules!` fragment would leave it,
/// is never met, and every tree after `start` is taken.
fn tokens_between(start: Cursor<'_>, end: Cursor<'_>) -> TokenStream {
    std::iter::successors(Some(start), next_tree)
        .take_while(|cursor| *cursor != end)
        .filter_map(|cursor| cursor.token_tree())
        .map(|(tree, _)| tree)
        .collect()
}

/// The cursor after the token tree at `cursor`, if there is one.
fn next_tree<'a>(cursor: &Cursor<'a>) -> Option<Cursor<'a>> {
    cursor.token_tree().map(|(_, next)| next)
}
