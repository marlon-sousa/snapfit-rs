//! Adapter: the tokens of an attribute's settings without the empty
//! entries among them, for a message that says what to write. Plays the
//! role of its parent.

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

/// `tokens` without each comma that ends an empty entry, such as the second
/// of `a = 1,, b = 2`, also inside parentheses and square brackets, as in
/// `deps = [a,, b]`. A comma may be needed where it is kept: in code, which
/// braces hold, in a macro's or an attribute's own tokens, and right after a
/// `<`, which may compare.
pub(super) fn without_empty_entries(tokens: TokenStream) -> TokenStream {
    let trees: Vec<TokenTree> = tokens.into_iter().filter(is_written).collect();
    (0..trees.len())
        .filter_map(|last| trees.get(..=last))
        .filter_map(<[TokenTree]>::split_last)
        .filter(ends_no_empty_entry)
        .map(without_empty_entries_inside)
        .collect()
}

/// Whether `tree` is anything but the empty invisible group a
/// `macro_rules!` passes for a fragment that matched nothing.
fn is_written(tree: &TokenTree) -> bool {
    !matches!(tree, TokenTree::Group(group)
        if group.delimiter() == Delimiter::None && group.stream().is_empty())
}

/// Whether `tree`, after the trees `before` it, is anything but a comma
/// with no entry before it.
fn ends_no_empty_entry((tree, before): &(&TokenTree, &[TokenTree])) -> bool {
    !is_punct(tree, ',') || before.last().is_some_and(is_no_comma)
}

fn without_empty_entries_inside((tree, before): (&TokenTree, &[TokenTree])) -> TokenTree {
    match tree {
        TokenTree::Group(group) if holds_entries(group, before) => {
            let inside = without_empty_entries(group.stream());
            Group::new(group.delimiter(), inside).into()
        }
        tree => tree.clone(),
    }
}

/// Whether `group`, after the trees `before` it, holds neither code nor the
/// tokens of a macro call or of an attribute, such as `m!(a,, b)`.
fn holds_entries(group: &Group, before: &[TokenTree]) -> bool {
    group.delimiter() != Delimiter::Brace && !before.last().is_some_and(is_a_bang_or_a_hash)
}

fn is_a_bang_or_a_hash(tree: &TokenTree) -> bool {
    is_punct(tree, '!') || is_punct(tree, '#')
}

fn is_no_comma(tree: &TokenTree) -> bool {
    !is_punct(tree, ',')
}

fn is_punct(tree: &TokenTree, character: char) -> bool {
    matches!(tree, TokenTree::Punct(punct) if punct.as_char() == character)
}
