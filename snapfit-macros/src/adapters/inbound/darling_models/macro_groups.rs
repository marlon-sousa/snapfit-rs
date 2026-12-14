//! Adapter: an attribute's settings without the invisible group a
//! `macro_rules!` puts around a value it passes as a fragment such as
//! `$v:expr`, when that value is one group in brackets, since darling reads
//! no list through it, as in `async $v` with `$v` set to `(true)`. Plays the
//! role of its parent.

use itertools::Itertools;
use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

/// `tokens`, every invisible group that holds only one group in brackets
/// replaced by that group, at every depth. The value reads the same either
/// way, since a group in brackets is read whole whatever surrounds it.
/// Tokens that hold no invisible group are kept as the compiler gave them,
/// since rebuilt tokens print with spaces the user did not write, such as
/// `a ::<b>`.
pub(super) fn without_macro_groups(tokens: TokenStream) -> TokenStream {
    if holds_a_macro_group(&tokens) {
        tokens.into_iter().map(without_macro_group).collect()
    } else {
        tokens
    }
}

fn without_macro_group(token: TokenTree) -> TokenTree {
    let TokenTree::Group(group) = token else {
        return token;
    };
    if group.delimiter() != Delimiter::None && !holds_a_macro_group(&group.stream()) {
        return TokenTree::Group(group);
    }
    let inside = without_macro_groups(group.stream());
    match bracketed_alone(group.delimiter(), &inside) {
        Some(bracketed) => bracketed,
        None => TokenTree::Group(regrouped(&group, inside)),
    }
}

/// Whether `tokens` hold an invisible group, at any depth.
fn holds_a_macro_group(tokens: &TokenStream) -> bool {
    tokens.clone().into_iter().any(is_or_holds_a_macro_group)
}

fn is_or_holds_a_macro_group(token: TokenTree) -> bool {
    match token {
        TokenTree::Group(group) => {
            group.delimiter() == Delimiter::None || holds_a_macro_group(&group.stream())
        }
        _ => false,
    }
}

/// The one group in brackets an invisible group holds.
fn bracketed_alone(delimiter: Delimiter, inside: &TokenStream) -> Option<TokenTree> {
    let only = inside.clone().into_iter().exactly_one().ok()?;
    match (delimiter, &only) {
        (Delimiter::None, TokenTree::Group(group)) if group.delimiter() != Delimiter::None => {
            Some(only)
        }
        _ => None,
    }
}

/// `group` holding `inside` instead, at its own span.
fn regrouped(group: &Group, inside: TokenStream) -> Group {
    let mut regrouped = Group::new(group.delimiter(), inside);
    regrouped.set_span(group.span());
    regrouped
}

#[cfg(test)]
mod tests;
