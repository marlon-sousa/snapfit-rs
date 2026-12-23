//! Tests: each problem of the settings inside `field_defaults` is refused at
//! the setting it is about.

use quote::quote;

use super::errors_of;
use crate::domain::{SettingPlace, SettingPosition};
use crate::test_support::message_and_place;

/// The setting at `inner` of the `field_defaults` at `outer`.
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

#[test]
fn a_literal_and_an_unknown_setting_are_refused_each_time_at_themselves() {
    let refusals: Vec<_> = errors_of(quote!(field_defaults("a", r#falible = true, "a", falible)))
        .iter()
        .map(message_and_place)
        .collect();

    let literal = "Unexpected meta-item format `literal`";
    let falible = "field_defaults has no setting 'falible'; did you mean fallible?";
    assert_eq!(
        refusals,
        [
            (literal.to_owned(), inside(0, 0)),
            (falible.to_owned(), inside(0, 1)),
            (literal.to_owned(), inside(0, 2)),
            (falible.to_owned(), inside(0, 3)),
        ]
    );
}
