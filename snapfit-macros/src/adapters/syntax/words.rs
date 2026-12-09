//! Adapter: the words a user writes, read as rustc reads them. Plays the
//! role of its parent.

use std::str::FromStr;

use syn::ext::IdentExt;

/// The word of `W` an identifier is, written plain or raw, as `r#singleton`,
/// which rustc reads as `singleton`.
pub(crate) fn ident_word<W: FromStr>(ident: &syn::Ident) -> Option<W> {
    ident.unraw().to_string().parse().ok()
}

/// Whether an identifier is `word`, written plain or raw.
pub(crate) fn is_word(ident: &syn::Ident, word: &str) -> bool {
    ident.unraw() == word
}
