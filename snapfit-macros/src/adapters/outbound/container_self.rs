//! Adapter: code written outside the container's `impl`, in a provider or a
//! factory's inputs, with every `Self` the user wrote naming the container,
//! as it does in the container's own getters.

use proc_macro2::{Group, Ident, TokenStream, TokenTree};

/// `tokens` with each `Self` written as `container`, at the span of that
/// `Self`, inside every group too.
pub(super) fn container_self(tokens: TokenStream, container: &Ident) -> TokenStream {
    tokens
        .into_iter()
        .map(|token| container_self_token(token, container))
        .collect()
}

fn container_self_token(token: TokenTree, container: &Ident) -> TokenTree {
    match token {
        TokenTree::Ident(ident) if ident == "Self" => {
            let mut named = container.clone();
            named.set_span(ident.span());
            TokenTree::Ident(named)
        }
        TokenTree::Group(group) => {
            let mut renamed =
                Group::new(group.delimiter(), container_self(group.stream(), container));
            renamed.set_span(group.span());
            TokenTree::Group(renamed)
        }
        TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => token,
    }
}

#[cfg(test)]
mod tests;
