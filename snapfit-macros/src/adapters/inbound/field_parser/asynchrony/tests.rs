use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use rstest::rstest;
use syn::parse_quote;

use super::super::tests::parsed_field;
use crate::domain::{Execution, FieldSetting, SettingPlace, SettingPosition};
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
#[case::written_false(quote!(async = false), Execution::Sync.into())]
#[case::false_through_a_macro({
    let no = through_a_macro(quote!(false));
    quote!(async = #no)
}, Execution::Sync.into())]
#[case::written_true(quote!(async = true), Execution::Async.into())]
#[case::true_through_a_macro({
    let yes = through_a_macro(quote!(true));
    quote!(async = #yes)
}, Execution::Async.into())]
#[case::beside_fallible(quote!(fallible = true, async = true), Execution::Async.into())]
fn async_is_read_as_the_boolean_it_is_given_and_unwritten_when_left_out(
    #[case] settings: TokenStream,
    #[case] expected: FieldSetting<Execution>,
) {
    let dependency = parsed_field(&field(settings)).unwrap();

    assert_eq!(dependency.execution, expected);
}

#[rstest]
#[case::bare(
    quote!(async),
    "field 'db': async needs a value; write async = true to have the container await what builds the field, or leave async out"
)]
#[case::quoted(
    quote!(async = "true"),
    "field 'db': async takes true or false, not \"true\"; write async = true, or async = false"
)]
#[case::a_number(
    quote!(async = 1),
    "field 'db': async takes true or false, not 1; write async = true, or async = false"
)]
#[case::in_parentheses(
    quote!(async(true)),
    "field 'db': async takes its value after '=', not in parentheses; write async = true, or async = false"
)]
#[case::in_square_brackets(
    quote!(async[true]),
    "field 'db': async takes its value after '=', not in square brackets; write async = true, or async = false"
)]
#[case::in_braces(
    quote!(async{true}),
    "field 'db': async takes its value after '=', not in braces; write async = true, or async = false"
)]
#[case::empty_square_brackets(
    quote!(async[]),
    "field 'db': async takes its value after '=', not in square brackets; write async = true, or async = false"
)]
#[case::in_braces_through_a_macro(
    through_a_macro(quote!(async{true})),
    "field 'db': async takes its value after '=', not in braces; write async = true, or async = false"
)]
fn async_without_a_boolean_is_refused_at_the_field_asking_for_one(
    #[case] settings: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(settings), [expected]);
}

#[rstest]
#[case::written_true(quote!(async = true), Some(format_ident!("async")))]
#[case::written_false(quote!(async = false), None)]
#[case::left_out(quote!(), None)]
fn only_an_async_field_keeps_its_async_word_for_the_span_of_its_await(
    #[case] settings: TokenStream,
    #[case] expected: Option<syn::Ident>,
) {
    let dependency = parsed_field(&field(settings)).unwrap();

    assert_eq!(dependency.syntax.asynchrony, expected);
}

#[test]
fn async_given_twice_is_refused_in_snapfit_s_words() {
    let errors = messages(quote!(async = true, async = false));

    assert_eq!(
        errors,
        ["field 'db': the setting 'async' is written more than once; keep one"]
    );
}

#[test]
fn a_bare_async_is_reported_with_the_field_s_other_problems() {
    let errors = messages(quote!(async, fallible, build = factroy));

    assert_eq!(
        errors,
        [
            "build = factroy on field 'db' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(factroy) to call a function of that name",
            "field 'db': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out",
            "field 'db': async needs a value; write async = true to have the container await what builds the field, or leave async out",
        ]
    );
}

#[test]
fn async_written_again_in_other_brackets_is_refused_at_the_copy_beside_each_copy_s_brackets() {
    let refusals: Vec<_> = parsed_field(&field(quote!(async[true], async{true})))
        .unwrap_err()
        .iter()
        .map(message_and_place)
        .collect();

    let copy = Some(SettingPlace::Field(SettingPosition::new(1)));
    let in_brackets = |brackets| {
        format!(
            "field 'db': async takes its value after '=', not in {brackets}; write async = true, or async = false"
        )
    };
    assert_eq!(
        refusals,
        [
            (in_brackets("square brackets"), None),
            (
                "field 'db': the setting 'async' is written more than once; keep one".to_owned(),
                copy
            ),
            (in_brackets("braces"), copy),
        ]
    );
}
