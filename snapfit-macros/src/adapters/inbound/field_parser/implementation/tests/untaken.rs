//! Tests: `implementation` or `implementations` whose brackets, or the
//! one list they hold, hold an entry that is no type the container can
//! build is asked for one list, or for its type, never told to copy that
//! entry, which `implementations` refuses as it would in a list after `=`.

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

const BETWEEN_TWO_COMMAS: &str = "field 'reader': implementations has an entry with no type between two commas; remove the extra comma, or write the type";
const DYN_READER: &str = "field 'reader': 'dyn Reader' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]";

/// What the brackets right after `implementations` hold, or the one list
/// they hold, is read as the list after `=` it would be, so that each
/// entry is refused as it is there.
#[rstest]
#[case::a_list_through_a_macro_in_braces(
    in_braces_through_a_macro(),
    "implementations{[dyn Reader]}",
    DYN_READER
)]
#[case::a_list_through_a_macro_in_parentheses(in_parentheses_through_a_macro(quote!(implementations)), "implementations([dyn Reader])", DYN_READER)]
#[case::two_commas(quote!(implementations{Postgres,,}), "implementations{Postgres,,}", BETWEEN_TWO_COMMAS)]
#[case::a_lone_comma(quote!(implementations{,}), "implementations{,}", BETWEEN_TWO_COMMAS)]
#[case::two_commas_in_one_list(quote!(implementations([Postgres,,])), "implementations([Postgres,,])", BETWEEN_TWO_COMMAS)]
#[case::a_type_beside_no_type(quote!(implementations{Postgres, dyn Reader}), "implementations{Postgres, dyn Reader}", DYN_READER)]
#[case::one_list_before_a_trailing_comma(quote!(implementations([Postgres, dyn Reader],)), "implementations([Postgres, dyn Reader],)", DYN_READER)]
fn implementations_given_an_entry_that_is_no_type_in_brackets_is_asked_for_one_list_beside_the_entry_s_problem(
    #[case] settings: TokenStream,
    #[case] written: &str,
    #[case] entry: &str,
) {
    assert_eq!(
        messages(settings),
        [
            format!(
                "field 'reader': '{written}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
            ),
            entry.to_owned(),
        ]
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
