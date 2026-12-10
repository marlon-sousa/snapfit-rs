//! Tests: the fields that `Default::default()` would build though they are
//! async or fallible, by their own setting or by a default.

use rstest::rstest;

use super::super::*;
use crate::domain::{DependencyName, FunctionName};
use crate::test_support::{container, dependency};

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
#[case::own_default_that_writes_async(
    DefaultBuild::Own,
    Execution::Async.into(),
    FieldSetting::Unwritten,
    vec![cannot_await(SettingSource::Field, DefaultBuild::Own)]
)]
#[case::own_default_that_writes_fallible(
    DefaultBuild::Own,
    FieldSetting::Unwritten,
    Fallibility::Fallible.into(),
    vec![cannot_fail(SettingSource::Field, DefaultBuild::Own)]
)]
#[case::own_default_that_writes_async_with_a_fallible_default(
    DefaultBuild::Own,
    Execution::Async.into(),
    FieldSetting::Defaulted(Fallibility::Fallible),
    vec![
        cannot_await(SettingSource::Field, DefaultBuild::Own),
        cannot_fail(SettingSource::FieldDefaults, DefaultBuild::Own),
    ]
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
