use rstest::rstest;

use super::*;
use crate::domain::Lifecycle;
use crate::test_support::{container, dependency};

mod violations;

fn defaults(execution: Option<Execution>, fallibility: Option<Fallibility>) -> FieldDefaults {
    let mut defaults = FieldDefaults::new();
    defaults.execution = execution;
    defaults.fallibility = fallibility;
    defaults
}

#[rstest]
#[case::no_defaults(None, FieldSetting::Unwritten, FieldSetting::Unwritten)]
#[case::a_default_reaches_a_field_that_does_not_say(
    Some(Execution::Async),
    FieldSetting::Unwritten,
    FieldSetting::Defaulted(Execution::Async)
)]
#[case::the_field_s_own_async_false_wins(
    Some(Execution::Async),
    Execution::Sync.into(),
    Execution::Sync.into()
)]
#[case::the_field_s_own_async_true_wins(
    Some(Execution::Sync),
    Execution::Async.into(),
    Execution::Async.into()
)]
fn each_field_takes_the_container_s_async_unless_it_writes_its_own(
    #[case] default: Option<Execution>,
    #[case] written: FieldSetting<Execution>,
    #[case] expected: FieldSetting<Execution>,
    #[values(Lifecycle::Singleton, Lifecycle::Transient)] lifecycle: Lifecycle,
) {
    let mut field = dependency("db", &[]);
    field.lifecycle = lifecycle;
    field.execution = written;
    let mut app = container(vec![field]);
    app.field_defaults = defaults(default, None);

    let followed = follow_field_defaults(&app);

    assert_eq!(followed.dependencies[0].execution, expected);
}

#[rstest]
#[case::a_default_reaches_a_field_that_does_not_say(
    FieldSetting::Unwritten,
    FieldSetting::Defaulted(Fallibility::Fallible)
)]
#[case::the_field_s_own_setting_wins(
    Fallibility::Infallible.into(),
    Fallibility::Infallible.into()
)]
fn each_field_takes_the_container_s_fallible_unless_it_writes_its_own(
    #[case] written: FieldSetting<Fallibility>,
    #[case] expected: FieldSetting<Fallibility>,
    #[values(Lifecycle::Singleton, Lifecycle::Transient)] lifecycle: Lifecycle,
) {
    let mut field = dependency("db", &[]);
    field.lifecycle = lifecycle;
    field.fallibility = written;
    let mut app = container(vec![field]);
    app.field_defaults = defaults(None, Some(Fallibility::Fallible));

    let followed = follow_field_defaults(&app);

    assert_eq!(followed.dependencies[0].fallibility, expected);
}
