use rstest::rstest;

use super::*;
use crate::domain::{DependencyName, FunctionName, Lifecycle};
use crate::test_support::{container, dependency};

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

fn region() -> DependencyName {
    DependencyName::new("region").unwrap()
}

fn cannot_await(from: SettingSource, build: DefaultBuild) -> DomainError {
    BuildProblem::DefaultCannotAwait {
        dependency: region(),
        from,
        build,
    }
    .into()
}

fn cannot_fail(from: SettingSource, build: DefaultBuild) -> DomainError {
    BuildProblem::DefaultCannotFail {
        dependency: region(),
        from,
        build,
    }
    .into()
}

/// The field `region`, a leaf or built by its own `build = default`, async
/// and fallible as given, in a container whose leaves `leaf` builds.
fn violations(
    build: DefaultBuild,
    execution: FieldSetting<Execution>,
    fallibility: FieldSetting<Fallibility>,
    leaf: Constructor,
) -> Vec<DomainError> {
    let mut field = dependency("region", &[]);
    if build == DefaultBuild::Own {
        field.construction = Some(Construction::Constructor(Constructor::Default));
    }
    field.execution = execution;
    field.fallibility = fallibility;
    let mut app = container(vec![field]);
    app.field_defaults.leaf = leaf;
    default_violations(&app)
}

#[rstest]
#[case::own_default_made_async(
    DefaultBuild::Own,
    FieldSetting::Defaulted(Execution::Async),
    FieldSetting::Unwritten,
    vec![cannot_await(SettingSource::FieldDefaults, DefaultBuild::Own)]
)]
#[case::own_default_made_fallible(
    DefaultBuild::Own,
    FieldSetting::Unwritten,
    FieldSetting::Defaulted(Fallibility::Fallible),
    vec![cannot_fail(SettingSource::FieldDefaults, DefaultBuild::Own)]
)]
#[case::own_default_made_both(
    DefaultBuild::Own,
    FieldSetting::Defaulted(Execution::Async),
    FieldSetting::Defaulted(Fallibility::Fallible),
    vec![
        cannot_await(SettingSource::FieldDefaults, DefaultBuild::Own),
        cannot_fail(SettingSource::FieldDefaults, DefaultBuild::Own),
    ]
)]
#[case::own_default_written_async_is_the_declaration_rules_to_refuse(
    DefaultBuild::Own,
    Execution::Async.into(),
    Fallibility::Fallible.into(),
    vec![]
)]
#[case::leaf_made_async(
    DefaultBuild::Leaf,
    FieldSetting::Defaulted(Execution::Async),
    FieldSetting::Unwritten,
    vec![cannot_await(SettingSource::FieldDefaults, DefaultBuild::Leaf)]
)]
#[case::leaf_that_writes_async(
    DefaultBuild::Leaf,
    Execution::Async.into(),
    FieldSetting::Unwritten,
    vec![cannot_await(SettingSource::Field, DefaultBuild::Leaf)]
)]
#[case::leaf_that_writes_fallible(
    DefaultBuild::Leaf,
    FieldSetting::Unwritten,
    Fallibility::Fallible.into(),
    vec![cannot_fail(SettingSource::Field, DefaultBuild::Leaf)]
)]
#[case::leaf_that_writes_async_false_and_fallible_false(
    DefaultBuild::Leaf,
    Execution::Sync.into(),
    Fallibility::Infallible.into(),
    vec![]
)]
fn a_field_default_would_build_is_refused_when_it_is_async_or_fallible(
    #[case] build: DefaultBuild,
    #[case] execution: FieldSetting<Execution>,
    #[case] fallibility: FieldSetting<Fallibility>,
    #[case] expected: Vec<DomainError>,
) {
    assert_eq!(
        violations(build, execution, fallibility, Constructor::Default),
        expected
    );
}

#[rstest]
#[case::new(Constructor::New)]
#[case::a_named_function(Constructor::Named(FunctionName::new("open").unwrap()))]
fn an_async_and_fallible_leaf_is_built_by_any_leaf_build_but_default(#[case] leaf: Constructor) {
    let violations = violations(
        DefaultBuild::Leaf,
        FieldSetting::Defaulted(Execution::Async),
        Fallibility::Fallible.into(),
        leaf,
    );

    assert!(violations.is_empty());
}

#[test]
fn a_field_with_deps_is_never_built_by_leaf_build() {
    let mut db = dependency("db", &["config"]);
    db.execution = FieldSetting::Defaulted(Execution::Async);
    let mut app = container(vec![dependency("config", &[]), db]);
    app.field_defaults.leaf = Constructor::Default;

    assert!(default_violations(&app).is_empty());
}
