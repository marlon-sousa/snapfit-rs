//! Test support: generated code laid out for a snapshot, or compared
//! without its layout.

/// `tokens`, which must hold whole items, laid out by prettyplease.
pub(crate) fn pretty(tokens: proc_macro2::TokenStream) -> String {
    prettyplease::unparse(&syn::parse2(tokens).unwrap())
}

/// Tokens as text without whitespace, so that a test compares code, not layout.
pub(crate) fn compact(tokens: impl ToString) -> String {
    tokens.to_string().split_whitespace().collect()
}
