//! Adapter: the spans of generated tokens shown at the user's tokens.
//! Plays the role of its parent.

use proc_macro2::Span;

#[cfg(test)]
mod tests;

/// The macro's own span, shown at `user`: rustc reports there, and still
/// takes the tokens for generated code, so that rustc 1.97 suggests no edit
/// of a call inside the user's tokens and clippy lints none of them as the
/// user's. A token with this span is read in edition 2024, snapfit-macros' own.
pub(crate) fn located_at(user: Span) -> Span {
    Span::call_site().located_at(user)
}

/// `name` with the macro's own span, shown at `user`, keeping its `r#`.
/// `gen`, a name before edition 2024 and reserved since, is written `r#gen`.
pub(crate) fn located_name(name: &syn::Ident, user: Span) -> syn::Ident {
    let span = located_at(user);
    if name == "gen" {
        return syn::Ident::new_raw("gen", span);
    }
    let mut located = name.clone();
    located.set_span(span);
    located
}

/// A method's name taken from a word the user wrote for something else,
/// shown at that word with the macro's own span.
pub(crate) fn borrowed_name(word: &syn::Ident) -> syn::Ident {
    located_name(word, word.span())
}
