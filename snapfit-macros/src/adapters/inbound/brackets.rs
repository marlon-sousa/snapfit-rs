//! Adapter: the brackets syn read a list in, in the domain's words. Plays
//! the role of its parent.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};
use syn::token;

use super::type_inspector::quoted_entries;
use crate::domain::{Brackets, Enclosure, ListEntries};

/// The brackets `delimiter` stands for.
pub(super) fn enclosure(delimiter: &syn::MacroDelimiter) -> Enclosure {
    match delimiter {
        syn::MacroDelimiter::Paren(_) => Enclosure::Parentheses,
        syn::MacroDelimiter::Bracket(_) => Enclosure::Brackets(Brackets::Square),
        syn::MacroDelimiter::Brace(_) => Enclosure::Brackets(Brackets::Curly),
    }
}

/// What the list's parentheses hold, or the other brackets it is written in.
pub(super) fn list_in_parentheses(list: &syn::MetaList) -> Result<&TokenStream, Brackets> {
    match enclosure(&list.delimiter) {
        Enclosure::Parentheses => Ok(&list.tokens),
        Enclosure::Brackets(brackets) => Err(brackets),
    }
}

/// A value in brackets right after a setting's word, such as the
/// `(Postgres)` of `implementation(Postgres)`.
pub(super) struct BracketedValue {
    pub(super) enclosure: Enclosure,
    pub(super) tokens: TokenStream,
}

/// The value in brackets ahead, if one is, also when a `macro_rules!`
/// passed it inside an invisible group, which syn's peek and its bracket
/// macros see through.
pub(super) fn value_in_brackets(input: ParseStream<'_>) -> syn::Result<Option<BracketedValue>> {
    let inside;
    let enclosure = if input.peek(token::Paren) {
        syn::parenthesized!(inside in input);
        Enclosure::Parentheses
    } else if input.peek(token::Bracket) {
        syn::bracketed!(inside in input);
        Enclosure::Brackets(Brackets::Square)
    } else if input.peek(token::Brace) {
        syn::braced!(inside in input);
        Enclosure::Brackets(Brackets::Curly)
    } else {
        return Ok(None);
    };
    let tokens = inside.parse()?;
    Ok(Some(BracketedValue { enclosure, tokens }))
}

/// What `tokens` hold as a list's entries when they hold a list in
/// square brackets at the start of an entry: the entries of the one list
/// they are, unless a list starts one of those, or else nested lists. An
/// array, such as `[u8; 4]`, is no list.
fn lists_within(tokens: &TokenStream) -> Option<ListEntries> {
    match one_list(tokens) {
        Some(entries) if starts_an_entry_with_a_list(&entries) => Some(ListEntries::Nested),
        Some(entries) => Some(written(entries)),
        None => starts_an_entry_with_a_list(tokens).then_some(ListEntries::Nested),
    }
}

/// What `tokens` hold as a list's entries, as [`lists_within`] says, or
/// an array's contents, such as `u8; 4`, or nothing.
pub(super) fn listed_within(tokens: &TokenStream) -> Option<ListEntries> {
    lists_within(tokens).or(is_an_array(tokens).then_some(ListEntries::Array))
}

fn starts_an_entry_with_a_list(tokens: &TokenStream) -> bool {
    entry_starts(tokens).iter().any(is_a_list)
}

/// What `tokens` hold as fields to list, no field starting with square
/// brackets: the entries of the one list they are, or `tokens`
/// themselves, unless square brackets, an array's included, start an
/// entry of what would be listed, or what would be listed is an array's
/// contents, such as `config; 4`.
pub(super) fn field_entries(tokens: &TokenStream) -> ListEntries {
    let entries = entries_to_list(tokens);
    match (
        entry_starts(&entries).iter().any(is_in_square_brackets),
        is_an_array(&entries),
    ) {
        (true, _) => ListEntries::Nested,
        (false, true) => ListEntries::Array,
        (false, false) => written(entries),
    }
}

/// What a setting would list from `tokens`: the entries of the one list
/// they are, or `tokens` themselves.
pub(super) fn entries_to_list(tokens: &TokenStream) -> TokenStream {
    one_list(tokens).unwrap_or_else(|| tokens.clone())
}

fn written(tokens: TokenStream) -> ListEntries {
    ListEntries::Written(quoted_entries(&tokens))
}

/// The entries of the one list in square brackets `tokens` are, also
/// before a trailing comma, or nothing.
pub(super) fn one_list(tokens: &TokenStream) -> Option<TokenStream> {
    entries_of_one_list.parse2(tokens.clone()).ok()
}

fn entries_of_one_list(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    let inside;
    syn::bracketed!(inside in input);
    input.parse::<Option<syn::Token![,]>>()?;
    let entries: TokenStream = inside.parse()?;
    match is_an_array(&entries) {
        true => Err(input.error("an array is no list")),
        false => Ok(entries),
    }
}

/// The first token of each entry of `tokens`, looking inside the
/// invisible groups of a `macro_rules!`.
fn entry_starts(tokens: &TokenStream) -> Vec<TokenTree> {
    let trees: Vec<TokenTree> = tokens.clone().into_iter().collect();
    trees
        .split(is_a_comma)
        .filter_map(<[TokenTree]>::first)
        .flat_map(through_invisible_groups)
        .collect()
}

fn through_invisible_groups(tree: &TokenTree) -> Vec<TokenTree> {
    match tree {
        TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
            entry_starts(&group.stream())
        }
        other => vec![other.clone()],
    }
}

fn is_a_comma(tree: &TokenTree) -> bool {
    matches!(tree, TokenTree::Punct(punct) if punct.as_char() == ',')
}

fn is_a_semicolon(tree: TokenTree) -> bool {
    matches!(tree, TokenTree::Punct(punct) if punct.as_char() == ';')
}

pub(super) fn is_an_array(tokens: &TokenStream) -> bool {
    tokens.clone().into_iter().any(is_a_semicolon)
}

fn is_in_square_brackets(tree: &TokenTree) -> bool {
    matches!(tree, TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket)
}

fn is_a_list(tree: &TokenTree) -> bool {
    matches!(tree, TokenTree::Group(group)
        if group.delimiter() == Delimiter::Bracket && !is_an_array(&group.stream()))
}

#[cfg(test)]
mod tests;
