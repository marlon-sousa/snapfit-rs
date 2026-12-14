//! Tests: the type suggested for brackets right after a setting's word.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::super::super::type_inspector::{is_buildable, is_nameable};
use super::suggested_type;
use crate::domain::SuggestedType;
use crate::test_support::through_a_macro;

fn one(written: &str) -> SuggestedType {
    SuggestedType::One(written.to_owned())
}

fn array(written: &str) -> SuggestedType {
    SuggestedType::Array(written.to_owned())
}

fn several(written: &str) -> SuggestedType {
    SuggestedType::Several(written.to_owned())
}

#[rstest]
#[case::generic_arguments_with_a_comma(
    quote!(std::collections::HashMap<String, u8>),
    one("std::collections::HashMap<String, u8>")
)]
#[case::generic_arguments_beside_another_type(
    quote!(std::collections::HashMap<String, u8>, Clock),
    several("std::collections::HashMap<String, u8>, Clock")
)]
#[case::a_lifetime(quote!(&'static Config), one("&'static Config"))]
#[case::a_trailing_comma(quote!(Config,), one("Config"))]
#[case::an_array_only_in_square_brackets(quote!(u8; 4), array("[u8; 4]"))]
#[case::an_array_held(quote!([u8; 4]), array("[u8; 4]"))]
#[case::an_array_held_in_parentheses(quote!(([u8; 4])), array("([u8; 4])"))]
#[case::two_types_with_no_comma(quote!(Config Clock), SuggestedType::NoType)]
#[case::a_type_beside_an_array_s_contents(quote!(Config, u8; 4), SuggestedType::NoType)]
#[case::two_trailing_commas(quote!(Config,,), SuggestedType::NoType)]
#[case::a_type_the_setting_does_not_take(quote!(impl Read), SuggestedType::NoType)]
#[case::types_through_a_macro(
    {
        let (disk, clock) = (through_a_macro(quote!(Disk)), through_a_macro(quote!(Clock)));
        quote!(#disk, #clock)
    },
    several("Disk, Clock")
)]
#[case::an_array_s_type_through_a_macro(
    {
        let clock = through_a_macro(quote!(Clock));
        quote!(#clock; 4)
    },
    array("[Clock; 4]")
)]
#[case::one_type_through_a_macro_before_a_trailing_comma(
    {
        let disk = through_a_macro(quote!(Disk));
        quote!(#disk,)
    },
    one("Disk")
)]
fn a_context_in_brackets_suggests_the_type_they_hold(
    #[case] tokens: TokenStream,
    #[case] expected: SuggestedType,
) {
    assert_eq!(suggested_type(&tokens, is_nameable), expected);
}

#[rstest]
#[case::a_trait_object(quote!(dyn Store), SuggestedType::NoType)]
#[case::one_type_through_a_macro(through_a_macro(quote!(Disk)), one("Disk"))]
#[case::an_array(quote!(Disk; 4), array("[Disk; 4]"))]
#[case::an_array_held(quote!([Disk; 4]), array("[Disk; 4]"))]
#[case::an_array_held_in_parentheses(quote!(([Disk; 4])), array("([Disk; 4])"))]
fn an_implementation_in_brackets_suggests_only_a_type_the_container_builds(
    #[case] tokens: TokenStream,
    #[case] expected: SuggestedType,
) {
    assert_eq!(suggested_type(&tokens, is_buildable), expected);
}
