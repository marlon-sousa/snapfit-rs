//! Tests: a quoted entry of `implementations` with no type in it, however
//! written, is told it holds no type, never that a comma is extra (#339).

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::tests::{about, messages_of};
use crate::test_support::through_a_macro;

fn messages(settings: TokenStream) -> Vec<String> {
    messages_of(&parse_quote!(#[singleton(build = factory, #settings)] db: Arc<Db>))
}

fn blank() -> String {
    about(
        "db",
        "implementations has a quoted entry with no type in it; write each type unquoted, such as implementations = [Postgres, Sqlite]",
    )
}

fn holding_an_entry_that_is_no_type(written: &str) -> String {
    about(
        "db",
        &format!(
            "'{written}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
        ),
    )
}

fn blank_through_a_macro() -> TokenStream {
    let blank = through_a_macro(quote!(""));
    quote!(implementations = [Postgres, #blank])
}

fn whole_list_through_a_macro() -> TokenStream {
    let whole = through_a_macro(quote!([Postgres, ""]));
    quote!(implementations = #whole)
}

fn through_a_macro_in_one_list_in_braces() -> TokenStream {
    let blank = through_a_macro(quote!(""));
    quote!(implementations{[Postgres, #blank]})
}

#[rstest]
#[case::empty(quote!(implementations = [Postgres, ""]), vec![blank()])]
#[case::spaces(quote!(implementations = ["  "]), vec![blank()])]
#[case::tab_and_newline(quote!(implementations = [Postgres, "\t\n"]), vec![blank()])]
#[case::raw(quote!(implementations = [Postgres, r"", r#" "#]), vec![blank(), blank()])]
#[case::through_a_macro(blank_through_a_macro(), vec![blank()])]
#[case::whole_list_through_a_macro(whole_list_through_a_macro(), vec![blank()])]
#[case::beside_an_extra_comma(
    quote!(implementations = ["", "  ", Postgres,,]),
    vec![
        blank(),
        blank(),
        about("db", "implementations has an entry with no type between two commas; remove the extra comma, or write the type"),
    ]
)]
#[case::in_one_list_in_braces(
    quote!(implementations{[Postgres, ""]}),
    vec![holding_an_entry_that_is_no_type("implementations{[Postgres, \"\"]}"), blank()]
)]
#[case::through_a_macro_in_one_list_in_braces(
    through_a_macro_in_one_list_in_braces(),
    vec![holding_an_entry_that_is_no_type("implementations{[Postgres, \"\"]}"), blank()]
)]
#[case::in_one_list_in_parentheses(
    quote!(implementations([Postgres, ""])),
    vec![holding_an_entry_that_is_no_type("implementations([Postgres, \"\"])"), blank()]
)]
#[case::beside_a_type_in_braces(
    quote!(implementations{Postgres, ""}),
    vec![holding_an_entry_that_is_no_type("implementations{Postgres, \"\"}"), blank()]
)]
#[case::alone_in_square_brackets(
    quote!(implementations[""]),
    vec![holding_an_entry_that_is_no_type("implementations[\"\"]"), blank()]
)]
fn a_quoted_blank_entry_is_told_it_holds_no_type_not_that_a_comma_is_extra(
    #[case] settings: TokenStream,
    #[case] expected: Vec<String>,
) {
    assert_eq!(messages(settings), expected);
}

#[test]
fn an_empty_byte_string_is_no_type() {
    assert_eq!(
        messages(quote!(implementations = [Postgres, b""])),
        [about(
            "db",
            "'b\"\"' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
        )]
    );
}
