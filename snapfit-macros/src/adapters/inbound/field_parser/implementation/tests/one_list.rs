//! Tests: `implementation` or `implementations` given lists in square
//! brackets, or an array, written in brackets right after the word.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::messages;
use crate::test_support::through_a_macro;

fn held_through_a_macro(ty: TokenStream) -> TokenStream {
    let ty = through_a_macro(ty);
    quote!(implementation(#ty))
}

/// `setting{u8; 4}`, with `u8` and `4` each passed through a macro.
fn array_through_a_macro(setting: TokenStream) -> TokenStream {
    let ty = through_a_macro(quote!(u8));
    let length = through_a_macro(quote!(4));
    quote!(#setting{#ty; #length})
}

fn in_braces_through_a_macro(list: TokenStream) -> TokenStream {
    let list = through_a_macro(list);
    quote!(implementations{#list})
}

#[rstest]
#[case::implementation_in_parentheses(quote!(implementation([Postgres])),
    "field 'reader': 'implementation([Postgres])' writes a list in parentheses, and implementation takes one type; to list the types a factory may return, write implementations = [Postgres]"
)]
#[case::implementation_in_braces(quote!(implementation{[Postgres]}),
    "field 'reader': 'implementation{[Postgres]}' writes a list in braces, and implementation takes one type; to list the types a factory may return, write implementations = [Postgres]"
)]
#[case::implementation_in_square_brackets(quote!(implementation[[Postgres, Sqlite]]),
    "field 'reader': 'implementation[[Postgres, Sqlite]]' writes a list in square brackets, and implementation takes one type; to list the types a factory may return, write implementations = [Postgres, Sqlite]"
)]
#[case::implementation_with_an_empty_list(quote!(implementation([])),
    "field 'reader': 'implementation([])' writes an empty list in parentheses; write the one type the container builds after an equals sign, such as implementation = StripeGateway"
)]
#[case::implementations_in_parentheses(quote!(implementations([Postgres])),
    "field 'reader': 'implementations([Postgres])' writes its types in parentheses; write them in square brackets: implementations = [Postgres]"
)]
#[case::implementations_in_braces(quote!(implementations{[Postgres]}),
    "field 'reader': 'implementations{[Postgres]}' writes its types in braces; write them in square brackets: implementations = [Postgres]"
)]
#[case::implementations_before_a_trailing_comma(quote!(implementations{[Postgres],}),
    "field 'reader': 'implementations{[Postgres],}' writes its types in braces; write them in square brackets: implementations = [Postgres]"
)]
#[case::implementations_in_square_brackets(quote!(implementations[[Postgres, Sqlite]]),
    "field 'reader': 'implementations[[Postgres, Sqlite]]' leaves out the equals sign before its square brackets; write implementations = [Postgres, Sqlite]"
)]
#[case::implementations_with_an_empty_list(quote!(implementations{[]}),
    "field 'reader': 'implementations{[]}' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::implementations_through_a_macro(in_braces_through_a_macro(quote!([Postgres, Sqlite])),
    "field 'reader': 'implementations{[Postgres, Sqlite]}' writes its types in braces; write them in square brackets: implementations = [Postgres, Sqlite]"
)]
#[case::an_empty_list_through_a_macro(in_braces_through_a_macro(quote!([])),
    "field 'reader': 'implementations{[]}' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::two_lists(quote!(implementations{[Postgres], [Sqlite]}),
    "field 'reader': 'implementations{[Postgres], [Sqlite]}' writes square brackets inside its braces; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::two_lists_in_parentheses(quote!(implementations([Postgres], [Sqlite])),
    "field 'reader': 'implementations([Postgres], [Sqlite])' writes square brackets inside its parentheses; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::two_lists_given_to_implementation(quote!(implementation([Postgres], [Postgres])),
    "field 'reader': 'implementation([Postgres], [Postgres])' writes square brackets inside its parentheses, and implementation takes one type; to list the types a factory may return, write them in one list, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_given_to_implementations(quote!(implementations([u8; 4])),
    "field 'reader': implementations takes its types in square brackets, such as implementations = [Postgres, Sqlite]; to name the one type the container builds, write implementation, without an s, such as implementation = Postgres"
)]
#[case::an_array_held_in_parentheses(quote!(implementation([u8; 4])),
    "field 'reader': 'implementation([u8; 4])' writes an array in parentheses, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::an_array_held_in_braces(quote!(implementation{[u8; 4]}),
    "field 'reader': 'implementation{[u8; 4]}' writes an array in braces, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::an_array_held_in_square_brackets(quote!(implementation[[u8; 4]]),
    "field 'reader': 'implementation[[u8; 4]]' writes an array in square brackets, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::a_list_inside_one_list(quote!(implementations([[Postgres]])),
    "field 'reader': 'implementations([[Postgres]])' writes square brackets inside its parentheses; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::a_list_inside_one_list_in_square_brackets(quote!(implementations[[[Postgres]]]),
    "field 'reader': 'implementations[[[Postgres]]]' writes square brackets inside its square brackets; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::a_list_inside_one_list_given_to_implementation(quote!(implementation([[Postgres]])),
    "field 'reader': 'implementation([[Postgres]])' writes square brackets inside its parentheses, and implementation takes one type; to list the types a factory may return, write them in one list, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_inside_one_list(quote!(implementations([[u8; 4]])),
    "field 'reader': 'implementations([[u8; 4]])' writes its types in parentheses; write them in square brackets: implementations = [[u8; 4]]"
)]
#[case::an_array_through_a_macro_in_parentheses(held_through_a_macro(quote!([u8; 4])),
    "field 'reader': 'implementation([u8; 4])' writes an array in parentheses, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::an_array_s_contents_in_square_brackets(quote!(implementations[u8; 4]),
    "field 'reader': 'implementations[u8; 4]' writes an array in square brackets; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_s_contents_in_braces(quote!(implementations{Postgres; 4}),
    "field 'reader': 'implementations{Postgres; 4}' writes an array in braces; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::several_semicolons(quote!(implementations{Postgres; Sqlite; Mysql}),
    "field 'reader': 'implementations{Postgres; Sqlite; Mysql}' writes an array in braces; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::a_semicolon_at_the_end(quote!(implementations[Postgres;]),
    "field 'reader': 'implementations[Postgres;]' writes an array in square brackets; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_s_contents_before_a_comma(quote!(implementations{u8; 4,}),
    "field 'reader': 'implementations{u8; 4,}' writes an array in braces; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_s_contents_in_parentheses(quote!(implementations(Postgres; 4)),
    "field 'reader': 'implementations(Postgres; 4)' writes an array in parentheses; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::a_held_array_in_braces(quote!(implementations{[u8; 4]}),
    "field 'reader': 'implementations{[u8; 4]}' writes its types in braces; write them in square brackets: implementations = [[u8; 4]]"
)]
#[case::a_held_array_in_square_brackets(quote!(implementations[[u8; 4]]),
    "field 'reader': 'implementations[[u8; 4]]' leaves out the equals sign before its square brackets; write implementations = [[u8; 4]]"
)]
#[case::a_held_array_through_a_macro_in_braces(in_braces_through_a_macro(quote!([u8; 4])),
    "field 'reader': 'implementations{[u8; 4]}' writes its types in braces; write them in square brackets: implementations = [[u8; 4]]"
)]
#[case::an_array_s_contents_through_a_macro(array_through_a_macro(quote!(implementations)),
    "field 'reader': 'implementations{u8; 4}' writes an array in braces; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_s_contents_through_a_macro_given_to_implementation(array_through_a_macro(quote!(implementation)),
    "field 'reader': 'implementation{u8; 4}' writes an array in braces, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::no_type_in_one_list_given_to_implementation(quote!(implementation([dyn Reader])),
    "field 'reader': 'implementation([dyn Reader])' writes a list in parentheses holding an entry that is no type the container can build, and implementation takes one type; write the one type the container builds after an equals sign, such as implementation = StripeGateway"
)]
#[case::an_expression_given_to_implementation(quote!(implementation{[Postgres, 1 + 2]}),
    "field 'reader': 'implementation{[Postgres, 1 + 2]}' writes a list in braces holding an entry that is no type the container can build, and implementation takes one type; write the one type the container builds after an equals sign, such as implementation = StripeGateway"
)]
#[case::a_list_beside_a_type(quote!(implementation(Postgres, [Sqlite])),
    "field 'reader': 'implementation(Postgres, [Sqlite])' writes square brackets inside its parentheses, and implementation takes one type; to list the types a factory may return, write them in one list, such as implementations = [Postgres, Sqlite]"
)]
#[case::one_list_before_two_commas(quote!(implementations([Postgres],,)),
    "field 'reader': 'implementations([Postgres],,)' writes square brackets inside its parentheses; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_in_braces(quote!(implementation{u8; 4}),
    "field 'reader': 'implementation{u8; 4}' writes an array in braces, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::an_array_in_square_brackets(quote!(implementation[u8; 4]),
    "field 'reader': 'implementation[u8; 4]' writes an array in square brackets, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
#[case::an_array_in_parentheses(quote!(implementation(u8; 4)),
    "field 'reader': 'implementation(u8; 4)' writes an array in parentheses, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
fn lists_or_an_array_in_brackets_are_told_what_to_write_instead(
    #[case] settings: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(settings), [expected]);
}

/// The entries are read as those of a list after `=`, so that each one
/// that is no type the container can build is refused as it is there.
#[rstest]
#[case::no_type_in_one_list(quote!(implementations([dyn Reader])), "implementations([dyn Reader])", "dyn Reader")]
#[case::no_type_in_braces(quote!(implementations{dyn Reader}), "implementations{dyn Reader}", "dyn Reader")]
#[case::no_type_in_square_brackets(quote!(implementations[impl Reader]), "implementations[impl Reader]", "impl Reader")]
#[case::an_expression_beside_a_type(quote!(implementations{[Postgres, 1 + 2]}), "implementations{[Postgres, 1 + 2]}", "1 + 2")]
fn entries_in_brackets_that_are_no_type_are_refused_after_the_brackets(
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
            format!(
                "field 'reader': '{entry}' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
            ),
        ]
    );
}

#[test]
fn each_implementation_given_a_list_is_refused_beside_its_repeat() {
    assert_eq!(
        messages(quote!(implementation([Postgres]), implementation{[Postgres]})),
        [
            "field 'reader': 'implementation([Postgres])' writes a list in parentheses, and implementation takes one type; to list the types a factory may return, write implementations = [Postgres]",
            "field 'reader': 'implementation{[Postgres]}' writes a list in braces, and implementation takes one type; to list the types a factory may return, write implementations = [Postgres]",
            "field 'reader': implementation is given more than once; give the field one type to build",
        ]
    );
}
