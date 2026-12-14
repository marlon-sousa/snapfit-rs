use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::quote;
use rstest::rstest;

use super::*;
use crate::test_support::through_a_macro;

/// The delimiters of every group in `tokens`, outermost first, depth first.
fn delimiters(tokens: TokenStream) -> Vec<Delimiter> {
    tokens.into_iter().flat_map(group_delimiters).collect()
}

fn group_delimiters(token: TokenTree) -> Vec<Delimiter> {
    match token {
        TokenTree::Group(group) => std::iter::once(group.delimiter())
            .chain(delimiters(group.stream()))
            .collect(),
        _ => Vec::new(),
    }
}

#[rstest]
#[case::parentheses(quote!((true)), Delimiter::Parenthesis)]
#[case::square_brackets(quote!([config]), Delimiter::Bracket)]
#[case::braces(quote!({ config }), Delimiter::Brace)]
#[case::empty_brackets(quote!([]), Delimiter::Bracket)]
fn a_macro_group_holding_one_bracketed_value_gives_way_to_its_brackets(
    #[case] value: TokenStream,
    #[case] brackets: Delimiter,
) {
    let value = through_a_macro(value);
    assert_eq!(
        delimiters(without_macro_groups(quote!(async #value))),
        [brackets]
    );
}

#[rstest]
#[case::a_word(quote!(true))]
#[case::brackets_and_more(quote!([config] + 1))]
#[case::two_bracketed_values(quote!((a)(b)))]
fn a_macro_group_holding_anything_else_stays(#[case] value: TokenStream) {
    let value = through_a_macro(value.clone());
    let kept = delimiters(value.clone());
    assert_eq!(
        delimiters(without_macro_groups(quote!(async = #value))),
        kept
    );
}

#[test]
fn a_macro_group_gives_way_at_every_depth_and_through_another() {
    let value = through_a_macro(through_a_macro(quote!((true))));
    assert_eq!(
        delimiters(without_macro_groups(quote!(field_defaults(async #value)))),
        [Delimiter::Parenthesis, Delimiter::Parenthesis]
    );
}
