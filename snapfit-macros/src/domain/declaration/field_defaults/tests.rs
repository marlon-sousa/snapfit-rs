use rstest::rstest;

use super::*;

#[rstest]
#[case::unwritten_takes_the_setting_s_own_default(FieldSetting::Unwritten, Execution::Sync)]
#[case::written(FieldSetting::Written(Execution::Async), Execution::Async)]
#[case::defaulted(FieldSetting::Defaulted(Execution::Async), Execution::Async)]
fn a_setting_is_what_the_field_or_the_container_says_or_its_own_default(
    #[case] setting: FieldSetting<Execution>,
    #[case] expected: Execution,
) {
    assert_eq!(setting.value(), expected);
}

#[rstest]
#[case::unwritten_takes_the_container_s_default(
    FieldSetting::Unwritten,
    Some(Fallibility::Fallible),
    FieldSetting::Defaulted(Fallibility::Fallible)
)]
#[case::the_field_s_own_setting_wins(
    FieldSetting::Written(Fallibility::Infallible),
    Some(Fallibility::Fallible),
    FieldSetting::Written(Fallibility::Infallible)
)]
#[case::no_default_leaves_it_unwritten(FieldSetting::Unwritten, None, FieldSetting::Unwritten)]
fn a_container_default_reaches_only_a_field_that_does_not_write_the_setting(
    #[case] setting: FieldSetting<Fallibility>,
    #[case] default: Option<Fallibility>,
    #[case] expected: FieldSetting<Fallibility>,
) {
    assert_eq!(setting.or_default_of(default), expected);
}

#[test]
fn a_container_without_field_defaults_builds_its_leaves_by_new_and_gives_no_setting() {
    let defaults = FieldDefaults::new();

    assert_eq!(defaults.leaf, Constructor::New);
    assert_eq!(defaults.execution, None);
    assert_eq!(defaults.fallibility, None);
}
