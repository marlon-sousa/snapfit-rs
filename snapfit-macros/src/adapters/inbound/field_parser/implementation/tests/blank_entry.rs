//! Tests: a quoted entry of `implementations` with no type in it, however
//! written, is told it holds no type, never that a comma is extra.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::super::tests::about;
use super::factory_messages as messages;
use crate::test_support::through_a_macro;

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
#[case::ideographic_space(quote!(implementations = [Postgres, "\u{3000}"]), vec![blank()])]
#[case::repeated_setting(
    quote!(implementations = [""], implementations = [""]),
    vec![
        blank(),
        blank(),
        about("db", "implementations is given more than once; list every type in one implementations setting"),
    ]
)]
#[case::beside_other_mistakes(
    quote!(implementations = ["", "Sqlite", impl Db, ,]),
    vec![
        blank(),
        about("db", "implementations takes types, not strings; write each unquoted, such as implementations = [Sqlite]"),
        about("db", "'impl Db' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"),
        about("db", "implementations has an entry with no type between two commas; remove the extra comma, or write the type"),
    ]
)]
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

#[rstest]
#[case::byte_string(quote!(b""), "'b\"\"'")]
#[case::c_string(quote!(c""), "'c\"\"'")]
fn an_empty_byte_or_c_string_is_no_type(#[case] entry: TokenStream, #[case] written: &str) {
    assert_eq!(
        messages(quote!(implementations = [Postgres, #entry])),
        [about(
            "db",
            &format!(
                "{written} is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
            )
        )]
    );
}
