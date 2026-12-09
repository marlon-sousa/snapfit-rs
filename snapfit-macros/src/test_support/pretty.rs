//! Test support: generated code laid out for a snapshot.

/// `tokens`, which must hold whole items, laid out by prettyplease.
pub(crate) fn pretty(tokens: proc_macro2::TokenStream) -> String {
    prettyplease::unparse(&syn::parse2(tokens).unwrap())
}
