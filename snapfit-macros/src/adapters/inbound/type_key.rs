//! Adapter: the key a policy compares a type by, spelt as rustc reads it.

use proc_macro2::{Group, TokenStream, TokenTree};
use syn::ext::IdentExt;

use super::type_inspector::compact_type_tokens;
use crate::domain::TypeKey;

/// The key of a type written as `tokens`: compacted as its name is, which
/// reads a group a `macro_rules!` puts around what it passes as what it
/// holds, with every raw identifier written plain.
pub(super) fn type_key(tokens: TokenStream) -> TypeKey {
    TypeKey::new(compact_type_tokens(plain_tokens(tokens)))
}

/// The tokens with every raw identifier written plain.
fn plain_tokens(tokens: TokenStream) -> TokenStream {
    tokens.into_iter().map(plain_tree).collect()
}

fn plain_tree(tree: TokenTree) -> TokenTree {
    match tree {
        TokenTree::Ident(ident) => TokenTree::Ident(ident.unraw()),
        TokenTree::Group(group) => {
            let mut inner = Group::new(group.delimiter(), plain_tokens(group.stream()));
            inner.set_span(group.span());
            TokenTree::Group(inner)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests;
