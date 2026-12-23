use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::*;
use crate::domain::{PlannedPositions, SettingPlace, SettingPosition};
use crate::test_support::{message_and_place, through_a_macro};

#[rstest]
#[case::introspection_as_a_word(
    quote!(introspection = maybe),
    "introspection takes true or false, not maybe; write introspection = false, or leave introspection out"
)]
#[case::introspection_as_a_number(
    quote!(introspection = 1),
    "introspection takes true or false, not 1; write introspection = false, or leave introspection out"
)]
#[case::introspection_quoted(
    quote!(introspection = "maybe"),
    "introspection takes true or false, not \"maybe\"; write introspection = false, or leave introspection out"
)]
#[case::introspection_through_a_macro(
    through_a_macro(quote!(introspection = maybe)),
    "introspection takes true or false, not maybe; write introspection = false, or leave introspection out"
)]
#[case::parent_as_a_number(
    quote!(parent = 3),
    "parent takes the path of the parent container, not 3; #[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
)]
#[case::introspection_in_a_group(
    quote!(introspection = (true)),
    "introspection takes true or false, not (true); write introspection = false, or leave introspection out"
)]
#[case::parent_through_a_macro(
    through_a_macro(quote!(parent = 3)),
    "parent takes the path of the parent container, not 3; #[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
)]
#[case::parent_as_a_call(
    quote!(parent = shop()),
    "parent takes the path of the parent container, not shop(); #[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
)]
fn a_planned_setting_with_a_value_it_does_not_take_is_refused_in_snapfit_s_words(
    #[case] args: TokenStream,
    #[case] message: &str,
) {
    let errors = parsed_attribute(args, &app_container()).unwrap_err();

    let refusals: Vec<_> = errors.iter().map(message_and_place).collect();
    assert_eq!(
        refusals,
        [(
            message.to_owned(),
            Some(SettingPlace::Container(SettingPosition::new(0)))
        )]
    );
}

#[rstest]
#[case::introspection_quoted_true(quote!(introspection = "true"), None, Introspection::On)]
#[case::introspection_quoted_false(quote!(introspection = "false"), None, Introspection::Off)]
#[case::parent_quoted(
    quote!(parent = "Shop"),
    Some(ParentSetting::Named(TypeName::new("Shop".to_owned()).unwrap())),
    Introspection::Off
)]
fn a_planned_setting_with_a_quoted_value_reads_it(
    #[case] args: TokenStream,
    #[case] parent: Option<ParentSetting>,
    #[case] introspection: Introspection,
) {
    let container = parsed_attribute(args, &app_container()).unwrap();

    assert_eq!(container.parent, parent);
    assert_eq!(container.introspection, introspection);
}

#[rstest]
#[case::introspection(quote!(introspection = maybe, introspection = maybe), "introspection", "introspection takes true or false, not maybe; write introspection = false, or leave introspection out")]
#[case::parent(quote!(parent = 3, parent = 3), "parent", "parent takes the path of the parent container, not 3; #[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet")]
fn a_planned_setting_written_twice_with_a_value_it_does_not_take_is_refused_for_each(
    #[case] args: TokenStream,
    #[case] setting: &str,
    #[case] message: &str,
) {
    let errors = parsed_attribute(args, &app_container()).unwrap_err();

    let refusals: Vec<_> = errors.iter().map(message_and_place).collect();
    let at = |index| Some(SettingPlace::Container(SettingPosition::new(index)));
    assert_eq!(
        refusals,
        [
            (message.to_owned(), at(0)),
            (
                format!("the setting '{setting}' is written more than once; keep one"),
                at(1)
            ),
            (message.to_owned(), at(1)),
        ]
    );
}

#[rstest]
#[case::left_out(quote!(crate = snapfit), None, None)]
#[case::beside_other_settings(
    quote!(crate = snapfit, introspection = true, concurrent_build = false, parent = Shop),
    Some(3),
    Some(1)
)]
#[case::with_no_value_and_in_brackets(quote!(parent, introspection[true]), Some(0), Some(1))]
#[case::through_a_macro(through_a_macro(quote!(parent = Shop)), Some(0), None)]
#[case::as_raw_names(quote!(r#parent = Shop, r#introspection = true), Some(0), Some(1))]
fn a_planned_setting_is_read_with_where_it_is_written(
    #[case] args: TokenStream,
    #[case] parent: Option<usize>,
    #[case] introspection: Option<usize>,
) {
    let container = parsed_attribute(args, &app_container()).unwrap();

    assert_eq!(
        container.planned_positions,
        PlannedPositions::new(
            parent.map(SettingPosition::new),
            introspection.map(SettingPosition::new)
        )
    );
}
