//! Adapter: the key a policy compares a type by, spelt as rustc reads it.

use proc_macro2::{Delimiter, Group, Ident, TokenStream, TokenTree};
use syn::ext::IdentExt;

use super::type_inspector::compact_type_tokens;
use crate::domain::TypeKey;

/// The key of a type written as `tokens`: compacted as its name is, with
/// every raw identifier written plain and every group a `macro_rules!` puts
/// around what it passes taken away.
pub(super) fn type_key(tokens: TokenStream) -> TypeKey {
    TypeKey::new(compact_type_tokens(plain_tokens(tokens)))
}

/// The tokens with every raw identifier written plain and each group of no
/// delimiter replaced by what it holds.
pub(super) fn plain_tokens(tokens: TokenStream) -> TokenStream {
    tokens.into_iter().flat_map(plain_tree).collect()
}

fn plain_tree(tree: TokenTree) -> TokenStream {
    match tree {
        TokenTree::Ident(ident) => TokenTree::Ident(plain_ident(&ident)).into(),
        TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
            plain_tokens(group.stream())
        }
        TokenTree::Group(group) => {
            let mut inner = Group::new(group.delimiter(), plain_tokens(group.stream()));
            inner.set_span(group.span());
            TokenTree::Group(inner).into()
        }
        other => other.into(),
    }
}

fn plain_ident(ident: &Ident) -> Ident {
    ident.unraw()
}

#[cfg(test)]
mod tests;
