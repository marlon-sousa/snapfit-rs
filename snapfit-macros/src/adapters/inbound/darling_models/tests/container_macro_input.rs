//! Tests: container attribute values that a `macro_rules!` passes as
//! `$e:expr`.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::*;
use crate::test_support::through_a_macro;

/// A container attribute's settings with `value`, passed as `$v:expr`,
/// right after `word`, and the same settings written by hand, each placed
/// in the attribute by `around`.
fn container_through_a_macro_and_by_hand(
    word: TokenStream,
    value: TokenStream,
    around: fn(TokenStream) -> TokenStream,
) -> [Result<ContainerAttrMeta, String>; 2] {
    let passed = through_a_macro(value.clone());
    [quote!(#word #passed), quote!(#word #value)].map(|setting| read_container(around(setting)))
}

fn read_container(tokens: TokenStream) -> Result<ContainerAttrMeta, String> {
    ContainerAttrMeta::from_tokens(tokens)
        .map(|read| read.settings)
        .map_err(|unreadable| format!("{unreadable:?}"))
}

fn on_the_container(setting: TokenStream) -> TokenStream {
    setting
}

fn in_field_defaults(setting: TokenStream) -> TokenStream {
    quote!(field_defaults(#setting))
}

#[rstest]
#[case::concurrent_build_in_parentheses(quote!(concurrent_build), quote!((true)), on_the_container)]
#[case::crate_in_parentheses(quote!(crate), quote!((snapfit)), on_the_container)]
#[case::crate_from_the_root_in_square_brackets(quote!(crate), quote!([::snapfit]), on_the_container)]
#[case::parent_in_parentheses(quote!(parent), quote!((Root)), on_the_container)]
#[case::introspection_in_square_brackets(quote!(introspection), quote!([true]), on_the_container)]
#[case::field_defaults_in_parentheses(quote!(field_defaults), quote!((fallible = true)), on_the_container)]
#[case::async_default_in_square_brackets(quote!(async), quote!([true]), in_field_defaults)]
#[case::leaf_build_in_parentheses(quote!(leaf_build), quote!((default)), in_field_defaults)]
fn a_container_setting_whose_brackets_a_macro_passes_is_read_as_if_written_by_hand(
    #[case] word: TokenStream,
    #[case] value: TokenStream,
    #[case] around: fn(TokenStream) -> TokenStream,
) {
    let [passed, by_hand] = container_through_a_macro_and_by_hand(word, value, around);
    assert_eq!(passed, by_hand);
}

#[test]
fn field_defaults_a_macro_passes_in_parentheses_are_read() {
    let defaults = through_a_macro(quote!((fallible = true)));
    assert!(ContainerAttrMeta::from_tokens(quote!(field_defaults #defaults)).is_ok());
}

#[rstest]
#[case::crate_in_square_brackets(quote!(crate[snapfit]))]
#[case::introspection_in_parentheses(quote!(introspection(false)))]
fn a_whole_container_setting_a_macro_passes_is_read_as_if_written_by_hand(
    #[case] setting: TokenStream,
) {
    let [passed, by_hand] = [through_a_macro(setting.clone()), setting].map(read_container);
    assert_eq!(passed, by_hand);
}

#[test]
fn a_whole_default_a_macro_passes_is_read_as_if_written_by_hand() {
    let setting = quote!(leaf_build(default));
    let [passed, by_hand] = [through_a_macro(setting.clone()), setting].map(read_defaults);
    assert_eq!(passed, by_hand);
    assert!(passed.contains("leaf_build: Some"));
}

/// The defaults `tokens` write, each read alone, as darling reads them.
fn read_defaults(tokens: TokenStream) -> String {
    format!(
        "{:?}",
        read_one_by_one::<FieldDefaultSettingsMeta>(tokens).map(|defaults| defaults.read)
    )
}
