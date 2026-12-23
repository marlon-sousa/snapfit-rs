//! Tests: `field_defaults` itself written in square brackets or braces.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::{errors_of, messages};
use crate::domain::{SettingPlace, SettingPosition};
use crate::test_support::{message_and_place, through_a_macro};

#[rstest]
#[case::empty_square_brackets(quote!(field_defaults[]), "square brackets")]
#[case::empty_braces(quote!(field_defaults{}), "braces")]
#[case::in_square_brackets_through_a_macro(
    through_a_macro(quote!(field_defaults[async = true])),
    "square brackets"
)]
fn field_defaults_in_other_brackets_names_them_however_written(
    #[case] args: TokenStream,
    #[case] brackets: &str,
) {
    assert_eq!(
        messages(args),
        [format!(
            "field_defaults takes its settings in parentheses, not in {brackets}, such as field_defaults(async = true)"
        )]
    );
}

#[test]
fn field_defaults_repeated_in_other_brackets_is_refused_at_the_copy_beside_each_copy_s_brackets() {
    let refusals: Vec<_> = errors_of(quote!(
        field_defaults[async = true],
        field_defaults{fallible = true}
    ))
    .iter()
    .map(message_and_place)
    .collect();

    let at = |index| Some(SettingPlace::Container(SettingPosition::new(index)));
    let in_brackets = |brackets| {
        format!(
            "field_defaults takes its settings in parentheses, not in {brackets}, such as field_defaults(async = true)"
        )
    };
    assert_eq!(
        refusals,
        [
            (in_brackets("square brackets"), at(0)),
            (
                "the setting 'field_defaults' is written more than once; keep one".to_owned(),
                at(1)
            ),
            (in_brackets("braces"), at(1)),
        ]
    );
}
