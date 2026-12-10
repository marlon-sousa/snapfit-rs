use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use rstest::rstest;
use syn::parse_quote;

use super::super::tests::parsed_field;
use crate::domain::{Fallibility, FieldSetting, SettingPlace, SettingPosition};
use crate::test_support::{message_and_place, through_a_macro};

/// The field `db` with `settings` in its `#[singleton(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[singleton(#settings)] db: Database)
}

fn messages(settings: TokenStream) -> Vec<String> {
    parsed_field(&field(settings))
        .unwrap_err()
        .into_iter()
        .map(|error| error.to_string())
        .collect()
}

#[rstest]
#[case::left_out(quote!(), FieldSetting::Unwritten)]
#[case::written_false(quote!(fallible = false), Fallibility::Infallible.into())]
#[case::false_through_a_macro({
    let no = through_a_macro(quote!(false));
    quote!(fallible = #no)
}, Fallibility::Infallible.into())]
#[case::written_true(quote!(fallible = true), Fallibility::Fallible.into())]
#[case::true_through_a_macro({
    let yes = through_a_macro(quote!(true));
    quote!(fallible = #yes)
}, Fallibility::Fallible.into())]
fn fallible_is_read_as_the_boolean_it_is_given_and_unwritten_when_left_out(
    #[case] settings: TokenStream,
    #[case] expected: FieldSetting<Fallibility>,
) {
    let dependency = parsed_field(&field(settings)).unwrap();
    assert_eq!(dependency.fallibility, expected);
}

#[test]
fn only_a_fallible_field_keeps_its_fallible_word_for_the_span_of_its_wrapping() {
    let fallible = parsed_field(&field(quote!(fallible = true))).unwrap();
    let infallible = parsed_field(&field(quote!(fallible = false))).unwrap();

    assert_eq!(fallible.syntax.fallible, Some(format_ident!("fallible")));
    assert_eq!(infallible.syntax.fallible, None);
}

#[rstest]
#[case::bare(
    quote!(fallible),
    "field 'db': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out"
)]
#[case::quoted(
    quote!(fallible = "yes"),
    "field 'db': fallible takes true or false, not \"yes\"; write fallible = true, or fallible = false"
)]
#[case::in_parentheses(
    quote!(fallible(true)),
    "field 'db': fallible takes its value after '=', not in parentheses; write fallible = true, or fallible = false"
)]
#[case::in_square_brackets(
    quote!(fallible[true]),
    "field 'db': fallible takes its value after '=', not in square brackets; write fallible = true, or fallible = false"
)]
#[case::in_braces(
    quote!(fallible{true}),
    "field 'db': fallible takes its value after '=', not in braces; write fallible = true, or fallible = false"
)]
#[case::empty_braces(
    quote!(fallible{}),
    "field 'db': fallible takes its value after '=', not in braces; write fallible = true, or fallible = false"
)]
#[case::in_braces_through_a_macro(
    through_a_macro(quote!(fallible{true})),
    "field 'db': fallible takes its value after '=', not in braces; write fallible = true, or fallible = false"
)]
fn fallible_without_a_boolean_is_refused_at_the_field_asking_for_one(
    #[case] settings: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(settings), [expected]);
}

#[test]
fn fallible_given_twice_is_refused_in_snapfit_s_words() {
    let errors = messages(quote!(fallible = true, fallible = false));

    assert_eq!(
        errors,
        ["field 'db': the setting 'fallible' is written more than once; keep one"]
    );
}

#[test]
fn a_bare_fallible_is_reported_with_the_field_s_other_problems() {
    let errors = messages(quote!(fallible, build = factroy));

    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().any(|error| error.contains("factroy")));
    assert!(
        errors
            .iter()
            .any(|error| error.contains("fallible needs a value"))
    );
}

#[test]
fn fallible_repeated_in_other_brackets_is_refused_at_the_copy_beside_each_copy_s_brackets() {
    let refusals: Vec<_> = parsed_field(&field(quote!(fallible[true], fallible{true})))
        .unwrap_err()
        .iter()
        .map(message_and_place)
        .collect();

    let copy = Some(SettingPlace::Field(SettingPosition::new(1)));
    let in_brackets = |brackets| {
        format!(
            "field 'db': fallible takes its value after '=', not in {brackets}; write fallible = true, or fallible = false"
        )
    };
    assert_eq!(
        refusals,
        [
            (in_brackets("square brackets"), None),
            (
                "field 'db': the setting 'fallible' is written more than once; keep one".to_owned(),
                copy
            ),
            (in_brackets("braces"), copy),
        ]
    );
}
