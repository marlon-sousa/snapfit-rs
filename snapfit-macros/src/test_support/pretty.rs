//! Test support: generated code laid out for a snapshot.

/// `tokens`, which hold whole items, laid out by prettyplease, one item after
/// another, so that a snapshot of them reads as code and a change to them
/// reads as a diff of lines.
pub(crate) fn pretty(tokens: proc_macro2::TokenStream) -> String {
    prettyplease::unparse(&syn::parse2(tokens).unwrap())
}
