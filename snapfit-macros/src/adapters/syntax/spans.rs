//! Adapter: the spans of generated tokens shown at the user's tokens.
//! Plays the role of its parent.

use proc_macro2::Span;

/// The macro's own span, shown at `user`: rustc reports there, and still
/// takes the tokens for generated code, so that rustc 1.97 suggests no edit
/// of a call inside the user's tokens and clippy lints none of them as the
/// user's. A token with this span is read in edition 2024, snapfit-macros' own.
pub(crate) fn located_at(user: Span) -> Span {
    Span::call_site().located_at(user)
}

/// A method's name taken from a word the user wrote for something else,
/// shown at that word with the macro's own span, keeping its `r#`.
pub(crate) fn borrowed_name(word: &syn::Ident) -> syn::Ident {
    let mut borrowed = word.clone();
    borrowed.set_span(located_at(word.span()));
    borrowed
}
