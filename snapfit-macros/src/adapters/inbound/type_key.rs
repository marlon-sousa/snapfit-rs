//! Adapter: the key a policy compares a type by, spelt as rustc reads it.

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use syn::ext::IdentExt;

use super::type_inspector::compact_type_tokens;
use crate::domain::TypeKey;

/// The key of a type written as `tokens`: compacted as its name is, with
/// every group a `macro_rules!` puts around what it passes taken away and
/// every raw identifier written plain.
pub(super) fn type_key(tokens: TokenStream) -> TypeKey {
    TypeKey::new(compact_type_tokens(plain_tokens(ungrouped(tokens))))
}

/// The tokens with each group of no delimiter replaced by what it holds,
/// wherever it is.
pub(super) fn ungrouped(tokens: TokenStream) -> TokenStream {
    tokens.into_iter().flat_map(ungrouped_tree).collect()
}

fn ungrouped_tree(tree: TokenTree) -> TokenStream {
    match tree {
        TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
            ungrouped(group.stream())
        }
        TokenTree::Group(group) => regrouped(&group, ungrouped(group.stream())).into(),
        other => other.into(),
    }
}

/// The tokens with every raw identifier written plain.
fn plain_tokens(tokens: TokenStream) -> TokenStream {
    tokens.into_iter().map(plain_tree).collect()
}

fn plain_tree(tree: TokenTree) -> TokenTree {
    match tree {
        TokenTree::Ident(ident) => TokenTree::Ident(ident.unraw()),
        TokenTree::Group(group) => regrouped(&group, plain_tokens(group.stream())),
        other => other,
    }
}

/// `group` holding `tokens`, with its delimiter and its span.
fn regrouped(group: &Group, tokens: TokenStream) -> TokenTree {
    let mut inner = Group::new(group.delimiter(), tokens);
    inner.set_span(group.span());
    TokenTree::Group(inner)
}

#[cfg(test)]
mod tests;
