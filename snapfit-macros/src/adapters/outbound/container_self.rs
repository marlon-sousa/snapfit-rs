//! Adapter: code written outside the container's `impl`, such as in a
//! provider, a factory's inputs, the factories trait or a dispatched type's
//! alias, with every `Self` the user wrote naming the container, as it does
//! in the container's own getters.

use proc_macro2::{Delimiter, Group, Ident, TokenStream, TokenTree};

#[cfg(test)]
mod tests;

/// The words that open an item in which `Self` names that item, such as an
/// `impl` written in a const block of a type.
const ITEMS_OF_THEIR_OWN: [&str; 5] = ["impl", "trait", "struct", "enum", "union"];

/// `tokens`, each `Self` replaced by `container`, shown where the `Self`
/// was, except within an item of its own.
pub(super) fn container_self(tokens: TokenStream, container: &Ident) -> TokenStream {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut rest = tokens.as_slice();
    std::iter::from_fn(|| {
        let (part, after) = next_part(rest, container)?;
        rest = after;
        Some(part)
    })
    .collect()
}

/// The first token, renamed, or the item of its own it opens, as written,
/// with the tokens after it.
fn next_part<'a>(
    tokens: &'a [TokenTree],
    container: &Ident,
) -> Option<(TokenStream, &'a [TokenTree])> {
    let (first, rest) = tokens.split_first()?;
    let Some(length) = item_length(first, rest) else {
        return Some((renamed(first.clone(), container).into(), rest));
    };
    let (item, rest) = tokens.split_at(length);
    Some((item.iter().cloned().collect(), rest))
}

/// How many tokens the item of its own that `first` opens takes, through
/// its body or its `;`; none when `first` opens no item, such as the
/// `impl` of `impl Display,`, whose `,` comes first.
fn item_length(first: &TokenTree, rest: &[TokenTree]) -> Option<usize> {
    let TokenTree::Ident(word) = first else {
        return None;
    };
    if !ITEMS_OF_THEIR_OWN.iter().any(|item| word == item) {
        return None;
    }
    let (end, closes_an_item) = rest
        .iter()
        .enumerate()
        .find_map(|(at, token)| item_end(token).map(|closes| (at, closes)))?;
    closes_an_item.then_some(end + 2)
}

/// Whether `token` ends an item, as a body or a `;` does, or what came
/// before it, as a `,` does; none when it does neither.
fn item_end(token: &TokenTree) -> Option<bool> {
    match token {
        TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => Some(true),
        TokenTree::Punct(punct) if punct.as_char() == ';' => Some(true),
        TokenTree::Punct(punct) if punct.as_char() == ',' => Some(false),
        TokenTree::Group(_) | TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {
            None
        }
    }
}

fn renamed(token: TokenTree, container: &Ident) -> TokenTree {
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
