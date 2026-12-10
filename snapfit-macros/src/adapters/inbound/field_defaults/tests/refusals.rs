//! Tests: a `field_defaults` that cannot be followed, and `leaf_build`
//! written where it was until 0.4.0, each refused at the setting.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::{errors_of, messages};
use crate::domain::{SettingPlace, SettingPosition};
use crate::test_support::{message_and_place, through_a_macro};

#[rstest]
#[case::bare(
    quote!(field_defaults),
    "the setting 'field_defaults' needs a value, such as field_defaults(leaf_build = default)"
)]
#[case::assigned(
    quote!(field_defaults = true),
    "field_defaults takes its settings in parentheses, not after '=', such as field_defaults(async = true)"
)]
#[case::empty(
    quote!(field_defaults()),
    "field_defaults() is empty, so it sets no default; a container can leave field_defaults out, or name a default in it, such as field_defaults(async = true)"
)]
#[case::in_brackets(
    quote!(field_defaults[async = true]),
    "field_defaults takes its settings in parentheses, not in square brackets, such as field_defaults(async = true)"
)]
#[case::in_braces(
    quote!(field_defaults{async = true}),
    "field_defaults takes its settings in parentheses, not in braces, such as field_defaults(async = true)"
)]
#[case::bare_async(
    quote!(field_defaults(async)),
    "async in field_defaults needs a value; write async = true to have the container await what builds each field that does not say, or leave async out"
)]
#[case::bare_fallible(
    quote!(field_defaults(fallible)),
    "fallible in field_defaults needs a value; write fallible = true to have the container return the error of each field that does not say, or leave fallible out"
)]
#[case::quoted_fallible(
    quote!(field_defaults(fallible = "true")),
    "fallible takes true or false, not \"true\"; write fallible = true, or fallible = false"
)]
#[case::async_in_parentheses(
    quote!(field_defaults(async(true))),
    "async takes its value after '=', not in parentheses; write async = true, or async = false"
)]
#[case::async_in_square_brackets(
    quote!(field_defaults(async[true])),
    "async takes its value after '=', not in square brackets; write async = true, or async = false"
)]
#[case::fallible_in_braces(
    quote!(field_defaults(fallible{true})),
    "fallible takes its value after '=', not in braces; write fallible = true, or fallible = false"
)]
#[case::fallible_in_square_brackets_through_a_macro(
    {
        let setting = through_a_macro(quote!(fallible[true]));
        quote!(field_defaults(#setting))
    },
    "fallible takes its value after '=', not in square brackets; write fallible = true, or fallible = false"
)]
#[case::leaf_build_factory(
    quote!(field_defaults(leaf_build = factory)),
    "leaf_build = factory cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open)"
)]
#[case::unknown(
    quote!(field_defaults(crate = di)),
    "Unknown field: `crate`. Available values: `async`, `fallible`, `leaf_build`"
)]
fn a_field_defaults_that_cannot_be_followed_is_refused_in_words(
    #[case] args: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(args), [expected]);
}

#[test]
fn every_problem_of_field_defaults_is_reported_together() {
    let errors = messages(quote!(
        concurrent_build = "yes",
        field_defaults(async, fallible = 1, bogus, async = true, leaf_build = factory)
    ));

    assert_eq!(
        errors,
        [
            "concurrent_build takes true or false, not \"yes\"; write concurrent_build = true, or concurrent_build = false",
            "async in field_defaults needs a value; write async = true to have the container await what builds each field that does not say, or leave async out",
            "fallible takes true or false, not 1; write fallible = true, or fallible = false",
            "leaf_build = factory cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open)",
            "Unknown field: `bogus`. Available values: `async`, `fallible`, `leaf_build`",
            "the setting 'async' is written more than once; keep one",
        ]
    );
}

#[test]
fn an_empty_field_defaults_is_reported_with_the_other_problems_and_at_each_copy() {
    let errors = errors_of(quote!(
        concurrent_build = "yes",
        field_defaults(),
        field_defaults()
    ));
    let refusals: Vec<_> = errors.iter().map(message_and_place).collect();

    let empty = "field_defaults() is empty, so it sets no default; a container can leave field_defaults out, or name a default in it, such as field_defaults(async = true)";
    let at = |position| Some(SettingPlace::Container(SettingPosition::new(position)));
    assert_eq!(
        refusals,
        [
            (
                "concurrent_build takes true or false, not \"yes\"; write concurrent_build = true, or concurrent_build = false".to_string(),
                at(0)
            ),
            (empty.to_string(), at(1)),
            (
                "the setting 'field_defaults' is written more than once; keep one".to_string(),
                at(2)
            ),
            (empty.to_string(), at(2)),
        ]
    );
}

fn inside(outer: usize, inner: usize) -> Option<SettingPlace> {
    Some(SettingPlace::FieldDefaults {
        outer: Some(SettingPosition::new(outer)),
        inner: SettingPosition::new(inner),
    })
}

#[test]
fn each_problem_inside_field_defaults_is_about_the_setting_inside_it() {
    let places: Vec<_> = errors_of(quote!(
        crate = snapfit,
        field_defaults(async = true, fallible = 1, bogus, async = false)
    ))
    .iter()
    .map(|error| error.setting_place())
    .collect();

    assert_eq!(places, [inside(1, 1), inside(1, 2), inside(1, 3)]);
}

#[test]
fn a_field_defaults_written_twice_is_refused_at_the_copy_and_its_value_still_checked() {
    let errors = errors_of(quote!(field_defaults(async = true), field_defaults(fallible)));
    let refusals: Vec<_> = errors.iter().map(message_and_place).collect();

    assert_eq!(
        refusals,
        [
            (
                "the setting 'field_defaults' is written more than once; keep one".to_string(),
                Some(SettingPlace::Container(SettingPosition::new(1)))
            ),
            (
                "fallible in field_defaults needs a value; write fallible = true to have the container return the error of each field that does not say, or leave fallible out".to_string(),
                inside(1, 0)
            ),
        ]
    );
}

#[test]
fn settings_in_other_brackets_and_one_written_again_are_each_refused_at_their_setting() {
    let refusals: Vec<_> = errors_of(quote!(field_defaults(
        async[true],
        fallible{true},
        async(true)
    )))
    .iter()
    .map(message_and_place)
    .collect();

    let async_in = |brackets| {
        format!(
            "async takes its value after '=', not in {brackets}; write async = true, or async = false"
        )
    };
    assert_eq!(
        refusals,
        [
            (async_in("square brackets"), inside(0, 0)),
            (
                "fallible takes its value after '=', not in braces; write fallible = true, or fallible = false".to_owned(),
                inside(0, 1)
            ),
            (
                "the setting 'async' is written more than once; keep one".to_owned(),
                inside(0, 2)
            ),
            (async_in("parentheses"), inside(0, 2)),
        ]
    );
}
