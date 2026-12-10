//! Tests: the brackets of a list, and of a value right after a setting's word.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse::Parser;

use super::{BracketedValue, list_in_parentheses, value_in_brackets};
use crate::domain::{Brackets, Enclosure};
use crate::test_support::through_a_macro;

/// The brackets and contents of the value at the start of `tokens`.
fn bracketed(tokens: TokenStream) -> Option<(Enclosure, String)> {
    let read = |input: syn::parse::ParseStream<'_>| {
        let value = value_in_brackets(input)?;
        input.parse::<TokenStream>()?;
        Ok(value)
    };
    read.parse2(tokens)
        .unwrap()
        .map(|BracketedValue { enclosure, tokens }| (enclosure, tokens.to_string()))
}

#[rstest]
#[case::parentheses(quote!((Disk)), Some((Enclosure::Parentheses, "Disk".to_owned())))]
#[case::square_brackets(
    quote!([Disk]),
    Some((Enclosure::Brackets(Brackets::Square), "Disk".to_owned()))
)]
#[case::braces(quote!({Disk}), Some((Enclosure::Brackets(Brackets::Curly), "Disk".to_owned())))]
#[case::empty(quote!([]), Some((Enclosure::Brackets(Brackets::Square), String::new())))]
#[case::through_a_macro(
    through_a_macro(quote!({Disk})),
    Some((Enclosure::Brackets(Brackets::Curly), "Disk".to_owned()))
)]
#[case::no_brackets(quote!(= Disk), None)]
fn a_value_in_brackets_is_read_with_its_brackets_also_through_a_macro(
    #[case] tokens: TokenStream,
    #[case] expected: Option<(Enclosure, String)>,
) {
    assert_eq!(bracketed(tokens), expected);
}

#[rstest]
#[case::parentheses(syn::parse_quote!(singleton(build = default)), Ok("build = default".to_owned()))]
#[case::square_brackets(syn::parse_quote!(singleton[build = default]), Err(Brackets::Square))]
#[case::braces(syn::parse_quote!(singleton{build = default}), Err(Brackets::Curly))]
fn a_list_gives_what_its_parentheses_hold_or_its_other_brackets(
    #[case] list: syn::MetaList,
    #[case] expected: Result<String, Brackets>,
) {
    assert_eq!(
        list_in_parentheses(&list).map(ToString::to_string),
        expected
    );
}
