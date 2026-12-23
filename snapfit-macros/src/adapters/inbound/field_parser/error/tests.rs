use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::tests::{messages_of, parsed_field};
use crate::domain::VariantNaming;
use crate::test_support::through_a_macro;

mod brackets;

/// The field `session` with `settings` in its `#[transient(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[transient(#settings)] session: Session)
}

/// Every problem the field reports, as the user reads it.
fn messages(settings: TokenStream) -> Vec<String> {
    messages_of(&field(settings))
}

#[rstest]
#[case::fallible_first(quote!(fallible = true, error = io::Error))]
#[case::among_others(
    quote!(
        deps = [vault],
        error = io::Error,
        fallible = true,
        build = factory
    )
)]
#[case::before_a_context(quote!(error = io::Error, context = &Choice, fallible = true))]
fn error_is_read_as_the_type_written_beside_the_other_settings(#[case] settings: TokenStream) {
    let failed: syn::Type = parse_quote!(io::Error);
    let declaration = parsed_field(&field(settings)).unwrap();
    assert_eq!(declaration.syntax.error.as_ref(), Some(&failed));
    assert_eq!(declaration.error.map(|error| error.ty), Some(failed));
}

#[test]
fn a_field_without_error_has_none() {
    let declaration = parsed_field(&field(quote!(fallible = true))).unwrap();
    assert_eq!(declaration.syntax.error, None);
    assert_eq!(declaration.error, None);
}

#[test]
fn an_error_passed_through_a_macro_is_kept_as_written() {
    let grouped = through_a_macro(quote!(OpenFailed));
    let declaration = parsed_field(&field(quote!(fallible = true, error = #grouped))).unwrap();
    assert!(matches!(
        declaration.syntax.error,
        Some(syn::Type::Group(_))
    ));
}

fn needs_a_type() -> String {
    "field 'session': error needs a type; write the type of the error that building the field returns, such as error = OpenFailed".to_string()
}

/// The refusal of `written` as no error type the container can name.
fn not_a_type(written: &str) -> String {
    format!(
        "field 'session': '{written}' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed"
    )
}

#[rstest]
#[case::bare(quote!(error), needs_a_type())]
#[case::empty_parentheses(quote!(error()), needs_a_type())]
#[case::empty_string(quote!(error = ""), needs_a_type())]
#[case::in_parentheses(
    quote!(error(OpenFailed)),
    "field 'session': 'error(OpenFailed)' writes its type in parentheses; write it after an equals sign: error = OpenFailed".to_string()
)]
#[case::in_square_brackets(
    quote!(error[OpenFailed]),
    "field 'session': 'error[OpenFailed]' writes its type in square brackets; write it after an equals sign: error = OpenFailed".to_string()
)]
#[case::in_braces(
    quote!(error{OpenFailed}),
    "field 'session': 'error{OpenFailed}' writes its type in braces; write it after an equals sign: error = OpenFailed".to_string()
)]
#[case::empty_square_brackets(quote!(error[]), needs_a_type())]
#[case::two_types_in_square_brackets(
    quote!(error[OpenFailed, Timeout]),
    "field 'session': 'error[OpenFailed, Timeout]' names several types in square brackets, and error takes one; write the type of the error that building the field returns, such as error = OpenFailed".to_string()
)]
#[case::one_type_before_a_trailing_comma_in_braces(
    quote!(error{OpenFailed,}),
    "field 'session': 'error{OpenFailed,}' writes its type in braces; write it after an equals sign: error = OpenFailed".to_string()
)]
#[case::one_type_before_a_trailing_comma_in_parentheses(
    quote!(error(OpenFailed,)),
    "field 'session': 'error(OpenFailed,)' writes its type in parentheses; write it after an equals sign: error = OpenFailed".to_string()
)]
#[case::an_array_in_square_brackets(
    quote!(error[u8; 4]),
    "field 'session': 'error[u8; 4]' writes an array in square brackets, and error takes one error type; write the type of the error that building the field returns, such as error = OpenFailed".to_string()
)]
#[case::an_array_type_through_a_macro_in_parentheses(
    { let ty = through_a_macro(quote!([u8; 4])); quote!(error(#ty)) },
    "field 'session': 'error([u8; 4])' writes an array in parentheses, and error takes one error type; write the type of the error that building the field returns, such as error = OpenFailed".to_string()
)]
#[case::a_type_through_a_macro_before_a_trailing_comma(
    { let error = through_a_macro(quote!(&'static Config)); quote!(error{#error,}) },
    "field 'session': 'error{&'static Config,}' writes its type in braces; write it after an equals sign: error = &'static Config".to_string()
)]
#[case::no_type_in_braces(
    quote!(error{OpenFailed,,}),
    "field 'session': 'error{OpenFailed,,}' writes its type in braces; write its type after an equals sign, such as error = OpenFailed".to_string()
)]
#[case::in_braces_through_a_macro(
    {
        let grouped = through_a_macro(quote!({OpenFailed}));
        quote!(error #grouped)
    },
    "field 'session': 'error{OpenFailed}' writes its type in braces; write it after an equals sign: error = OpenFailed".to_string()
)]
#[case::quoted(
    quote!(error = "OpenFailed"),
    "field 'session': error takes a type, not a string; write it unquoted: error = OpenFailed".to_string()
)]
#[case::impl_trait(quote!(error = impl Error), not_a_type("impl Error"))]
#[case::inferred(quote!(error = _), not_a_type("_"))]
#[case::self_type(quote!(error = Self), not_a_type("Self"))]
#[case::self_inside(quote!(error = Box<Self>), not_a_type("Box<Self>"))]
#[case::number(quote!(error = 3), not_a_type("3"))]
fn an_error_written_in_another_shape_is_refused_at_the_field(
    #[case] settings: TokenStream,
    #[case] expected: String,
) {
    assert_eq!(messages(quote!(fallible = true, #settings)), [expected]);
}

#[test]
fn self_passed_through_a_macro_is_refused_as_written_by_hand() {
    let grouped = through_a_macro(quote!(Self));
    assert_eq!(messages(quote!(fallible = true, error = #grouped)).len(), 1);
}

#[test]
fn a_second_error_is_refused_once() {
    assert_eq!(
        messages(quote!(fallible = true, error = A, error = B)),
        ["field 'session': error is given more than once; give the field one error type"]
    );
}

#[test]
fn every_problem_of_the_errors_is_reported_with_the_fields_other_problems() {
    assert_eq!(
        messages(quote!(error, error = 3, context, fallible)),
        [
            "field 'session': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out",
            "field 'session': context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
            "field 'session': error needs a type; write the type of the error that building the field returns, such as error = OpenFailed",
            "field 'session': '3' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed",
            "field 'session': error is given more than once; give the field one error type",
        ]
    );
}

#[test]
fn an_error_is_still_refused_beside_a_setting_the_attribute_does_not_have() {
    let found = messages(quote!(bogus, error));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].contains("has no setting 'bogus'"), "{found:?}");
    assert!(found[0].ends_with("context and error"), "{found:?}");
    assert!(found[1].contains("error needs a type"), "{found:?}");
}

#[rstest]
#[case::one_word(quote!(session), VariantNaming::Identifier)]
#[case::two_words(quote!(open_session), VariantNaming::Identifier)]
#[case::raw_keyword(quote!(r#type), VariantNaming::Identifier)]
#[case::leading_underscore(quote!(_1), VariantNaming::NotAnIdentifier)]
#[case::keyword_once_in_pascal_case(quote!(self_), VariantNaming::NotAnIdentifier)]
fn a_field_s_name_in_pascal_case_names_a_variant_unless_it_is_no_identifier_or_a_keyword(
    #[case] name: TokenStream,
    #[case] naming: VariantNaming,
) {
    let declared: syn::Field = parse_quote!(#[transient] #name: Session);
    assert_eq!(parsed_field(&declared).unwrap().variant_naming, naming);
}

#[test]
fn error_repeated_in_other_brackets_is_refused_for_each_copy_and_as_written_again() {
    assert_eq!(
        messages(quote!(error[OpenFailed], error { OpenFailed })),
        [
            "field 'session': 'error[OpenFailed]' writes its type in square brackets; write it after an equals sign: error = OpenFailed",
            "field 'session': 'error{OpenFailed}' writes its type in braces; write it after an equals sign: error = OpenFailed",
            "field 'session': error is given more than once; give the field one error type",
        ]
    );
}
