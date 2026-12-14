//! Tests: the brackets of a list, and of a value right after a setting's word.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse::Parser;

use super::{
    BracketedValue, field_entries, list_in_parentheses, listed_within, lists_within,
    value_in_brackets,
};
use crate::domain::{Brackets, Enclosure, ListEntries};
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

/// Entries to copy, as written.
fn written(entries: &str) -> Option<ListEntries> {
    Some(ListEntries::Written(entries.to_owned()))
}

const NESTED: Option<ListEntries> = Some(ListEntries::Nested);

fn in_one_list(entries: TokenStream) -> TokenStream {
    quote!([#entries])
}

fn a_list_through_a_macro_beside_an_entry() -> TokenStream {
    let list = through_a_macro(quote!([disk]));
    quote!(config, #list)
}

#[rstest]
#[case::one_list(quote!([config, disk]), written("config, disk"))]
#[case::one_list_through_a_macro(through_a_macro(quote!([config])), written("config"))]
#[case::entries(quote!(config, disk), None)]
#[case::two_lists(quote!([config], [disk]), NESTED)]
#[case::a_list_beside_an_entry(quote!(config, [disk]), NESTED)]
#[case::a_list_through_a_macro_beside_an_entry(a_list_through_a_macro_beside_an_entry(), NESTED)]
#[case::two_lists_without_a_comma(quote!([config] [disk]), NESTED)]
#[case::a_list_in_an_expression(quote!([config] + 1), NESTED)]
#[case::one_list_before_a_trailing_comma(quote!([config],), written("config"))]
#[case::one_list_before_two_commas(quote!([config],,), NESTED)]
#[case::one_list_through_two_macros(through_a_macro(through_a_macro(quote!([config]))), written("config"))]
#[case::a_list_inside_one_list(quote!([[config]]), NESTED)]
#[case::an_array_inside_one_list(quote!([[u8; 4]]), written("[u8; 4]"))]
#[case::a_list_after_an_entry_inside_one_list(quote!([config, [disk]]), NESTED)]
#[case::a_list_through_a_macro_inside_one_list(in_one_list(through_a_macro(quote!([config]))), NESTED)]
#[case::an_array_through_a_macro_inside_one_list(in_one_list(through_a_macro(quote!([u8; 4]))), written("[u8; 4]"))]
#[case::a_list_in_parentheses(quote!(([config])), None)]
#[case::an_index_inside_an_entry(quote!(config[0]), None)]
#[case::an_array(quote!([u8; 4]), None)]
#[case::an_array_beside_an_entry(quote!(Postgres, [u8; 4]), None)]
#[case::empty_list(quote!([]), written(""))]
#[case::empty(quote!(), None)]
fn lists_within_brackets_give_the_entries_of_one_list_or_say_they_nest(
    #[case] tokens: TokenStream,
    #[case] expected: Option<ListEntries>,
) {
    assert_eq!(lists_within(&tokens), expected);
}

#[rstest]
#[case::one_list(quote!([Postgres]), written("Postgres"))]
#[case::an_array_s_contents(quote!(Postgres; Sqlite), Some(ListEntries::Array))]
#[case::a_held_array(quote!([u8; 4]), None)]
#[case::one_type(quote!(Postgres), None)]
fn listed_within_brackets_also_finds_an_array_s_contents(
    #[case] tokens: TokenStream,
    #[case] expected: Option<ListEntries>,
) {
    assert_eq!(listed_within(&tokens), expected);
}

#[rstest]
#[case::one_list(quote!([config, disk]), written("config, disk"))]
#[case::one_list_through_a_macro(through_a_macro(quote!([config])), written("config"))]
#[case::entries(quote!(config, disk), written("config, disk"))]
#[case::two_lists(quote!([config], [disk]), NESTED)]
#[case::a_list_inside_one_list(quote!([[config]]), NESTED)]
#[case::a_list_through_a_macro_inside_one_list(in_one_list(through_a_macro(quote!([config]))), NESTED)]
#[case::an_array(quote!([config; 4]), NESTED)]
#[case::a_list_after_an_entry_inside_one_list(quote!([config, [disk]]), NESTED)]
#[case::an_array_inside_one_list(quote!([[config; 4]]), NESTED)]
#[case::an_array_through_a_macro_inside_one_list(in_one_list(through_a_macro(quote!([config; 4]))), NESTED)]
#[case::an_array_s_contents(quote!(config; 4), Some(ListEntries::Array))]
#[case::two_lists_without_a_comma(quote!([config] [disk]), NESTED)]
#[case::an_index_inside_one_list(quote!([config[0]]), written("config [0]"))]
#[case::an_index_inside_an_entry(quote!(config[0]), written("config [0]"))]
#[case::empty_list(quote!([]), written(""))]
#[case::empty(quote!(), written(""))]
fn fields_to_list_never_hold_square_brackets(
    #[case] tokens: TokenStream,
    #[case] expected: Option<ListEntries>,
) {
    assert_eq!(Some(field_entries(&tokens)), expected);
}
