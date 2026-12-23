//! Tests: what brackets right after `implementation` or
//! `implementations` hold is read as the value after `=` would be, kept
//! beside the refusal of the brackets, unless after `=` it would be no
//! value the setting reads either.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::parse_field;
use super::super::super::tests::about;
use super::{field, messages};
use crate::adapters::syntax::{FieldDeclaration, unwrapped};
use crate::domain::Implementation;
use crate::test_support::through_a_macro;

/// The field read, with the message of each refusal that leaves it usable.
fn read(settings: TokenStream) -> (FieldDeclaration, Vec<String>) {
    let (declaration, refused) = parse_field(&field(settings)).unwrap().into_parts();
    (
        declaration,
        refused.iter().map(ToString::to_string).collect(),
    )
}

/// Every error of a field that cannot be read, so that the container
/// checks nothing of it.
fn blocking(settings: TokenStream) -> Vec<String> {
    let errors = parse_field(&field(settings)).unwrap_err();
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn an_implementation_in_brackets_is_kept_beside_their_refusal() {
    let (declaration, refused) = read(quote!(implementation(DiskReader)));
    let disk: syn::Type = parse_quote!(DiskReader);
    let kept = declaration.syntax.implementation.as_ref().map(unwrapped);
    assert_eq!(kept, Some(&disk));
    assert!(matches!(
        declaration.implementation,
        Implementation::Named { .. }
    ));
    assert_eq!(
        refused,
        [
            "field 'reader': 'implementation(DiskReader)' writes its type in parentheses; write it after an equals sign: implementation = DiskReader"
        ]
    );
}

#[rstest]
#[case::between_commas_in_braces(
    quote!(build = factory, implementations{Disk, Memory}),
    2,
    "'implementations{Disk, Memory}' writes its types in braces; write them in square brackets: implementations = [Disk, Memory]"
)]
#[case::one_array_in_square_brackets(
    quote!(build = factory, implementations[[u8; 4]]),
    1,
    "'implementations[[u8; 4]]' leaves out the equals sign before its square brackets; write implementations = [[u8; 4]]"
)]
#[case::types_a_macro_passes_in_braces(
    {
        let (postgres, sqlite) = (through_a_macro(quote!(Postgres)), through_a_macro(quote!(Sqlite)));
        quote!(build = factory, implementations{#postgres, #sqlite})
    },
    2,
    "'implementations{Postgres, Sqlite}' writes its types in braces; write them in square brackets: implementations = [Postgres, Sqlite]"
)]
#[case::a_type_repeated(
    quote!(build = factory, implementations{Postgres, Postgres}),
    2,
    "'implementations{Postgres, Postgres}' writes its types in braces; write them in square brackets: implementations = [Postgres, Postgres]"
)]
#[case::an_array_beside_a_type(
    quote!(build = factory, implementations{Postgres, [u8; 4]}),
    2,
    "'implementations{Postgres, [u8; 4]}' writes its types in braces; write them in square brackets: implementations = [Postgres, [u8; 4]]"
)]
#[case::one_list_in_parentheses(
    quote!(build = factory, implementations([Disk])),
    1,
    "'implementations([Disk])' writes its types in parentheses; write them in square brackets: implementations = [Disk]"
)]
fn implementations_in_brackets_are_kept_beside_their_refusal(
    #[case] settings: TokenStream,
    #[case] types: usize,
    #[case] refusal: &str,
) {
    let (declaration, refused) = read(settings);
    assert!(
        matches!(&declaration.implementation, Implementation::Listed(listed) if listed.len() == types)
    );
    assert_eq!(refused, [format!("field 'reader': {refusal}")]);
}

#[rstest]
#[case::an_empty_list_in_parentheses(
    quote!(build = factory, implementations([])),
    "'implementations([])' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_empty_list_in_braces(
    quote!(build = factory, implementations{[],}),
    "'implementations{[],}' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_empty_list_in_square_brackets(
    quote!(build = factory, implementations[[]]),
    "'implementations[[]]' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::entries_with_no_comma_between(
    quote!(build = factory, implementations{"Postgres" Sqlite}),
    "'implementations{\"Postgres\" Sqlite}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
)]
#[case::an_array_given_to_implementation(
    quote!(implementation([u8; 4])),
    "'implementation([u8; 4])' writes an array in parentheses, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
)]
fn brackets_whose_contents_read_as_no_value_after_an_equals_sign_block_the_field(
    #[case] settings: TokenStream,
    #[case] refusal: &str,
) {
    assert_eq!(blocking(settings), [format!("field 'reader': {refusal}")]);
}

/// Two names with no comma between them read as one entry that is no
/// type, as after `=`, while a quoted name before another reads as no
/// list at all.
#[rstest]
#[case::unquoted(
    quote!(build = factory, implementations{Postgres Sqlite}),
    &[
        "'implementations{Postgres Sqlite}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]",
        "'Postgres Sqlite' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]",
    ]
)]
#[case::quoted(
    quote!(build = factory, implementations{"Postgres" Sqlite}),
    &["'implementations{\"Postgres\" Sqlite}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"]
)]
fn names_with_no_comma_between_read_as_after_an_equals_sign(
    #[case] settings: TokenStream,
    #[case] expected: &[&str],
) {
    let expected: Vec<String> = expected
        .iter()
        .copied()
        .map(|message| about("reader", message))
        .collect();
    assert_eq!(messages(settings), expected);
}

#[test]
fn a_quoted_blank_implementation_in_brackets_is_refused_as_after_an_equals_sign() {
    assert_eq!(
        messages(quote!(implementation[""])),
        [
            "field 'reader': 'implementation[\"\"]' writes its type in square brackets; write its type after an equals sign, such as implementation = StripeGateway",
            "field 'reader': implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway",
        ]
    );
}
