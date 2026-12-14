//! Tests: `implementation` or `implementations` whose brackets, or the
//! one list they hold, hold an entry that is no type the container can
//! build is asked for one list, or for its type, never told to copy that
//! entry.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::messages;
use crate::test_support::through_a_macro;

fn dyn_reader_listed_through_a_macro() -> TokenStream {
    through_a_macro(quote!([dyn Reader]))
}

fn in_braces_through_a_macro() -> TokenStream {
    let list = dyn_reader_listed_through_a_macro();
    quote!(implementations{#list})
}

fn in_parentheses_through_a_macro(setting: TokenStream) -> TokenStream {
    let list = dyn_reader_listed_through_a_macro();
    quote!(#setting(#list))
}

#[rstest]
#[case::a_list_through_a_macro_in_braces(
    in_braces_through_a_macro(),
    "implementations{[dyn Reader]}"
)]
#[case::a_list_through_a_macro_in_parentheses(in_parentheses_through_a_macro(quote!(implementations)), "implementations([dyn Reader])")]
#[case::two_commas(quote!(implementations{Postgres,,}), "implementations{Postgres,,}")]
#[case::a_lone_comma(quote!(implementations{,}), "implementations{,}")]
#[case::two_commas_in_one_list(quote!(implementations([Postgres,,])), "implementations([Postgres,,])")]
#[case::a_type_beside_no_type(quote!(implementations{Postgres, dyn Reader}), "implementations{Postgres, dyn Reader}")]
#[case::one_list_before_a_trailing_comma(quote!(implementations([Postgres, dyn Reader],)), "implementations([Postgres, dyn Reader],)")]
fn implementations_given_an_entry_that_is_no_type_in_brackets_is_asked_for_one_list(
    #[case] settings: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(
        messages(settings),
        [format!(
            "field 'reader': '{written}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
        )]
    );
}

#[test]
fn implementation_given_no_type_through_a_macro_is_asked_for_its_type() {
    assert_eq!(
        messages(in_parentheses_through_a_macro(quote!(implementation))),
        [
            "field 'reader': 'implementation([dyn Reader])' writes a list in parentheses holding an entry that is no type the container can build, and implementation takes one type; write the one type the container builds after an equals sign, such as implementation = StripeGateway"
        ]
    );
}
