//! Tests: a container planned once its fields follow its `field_defaults`.

use rstest::rstest;

use super::super::*;
use crate::domain::{
    BuildNeed, BuildProblem, Construction, Constructor, DefaultBuild, DependencyDeclaration,
    DependencyName, DomainError, Execution, Fallibility, FieldSetting, GraphProblem, Lifecycle,
    SettingSource, TypedErrorProblem,
};
use crate::test_support::{container, dependency};

#[test]
fn a_default_async_makes_every_singleton_async_and_the_plan_async() {
    let mut app = container(vec![dependency("db", &[]), dependency("cache", &[])]);
    app.field_defaults.execution = Some(Execution::Async);

    let plan = plan_container(&app).unwrap();

    assert_eq!(plan.execution, Execution::Async);
    assert!(
        plan.construction_order
            .iter()
            .all(|step| step.execution.is_async())
    );
}

#[test]
fn a_field_s_own_async_false_keeps_it_sync_under_a_default_async() {
    let mut config = dependency("config", &[]);
    config.execution = Execution::Sync.into();
    let mut app = container(vec![config, dependency("db", &["config"])]);
    app.field_defaults.execution = Some(Execution::Async);

    let plan = plan_container(&app).unwrap();

    let executions: Vec<_> = plan
        .construction_order
        .iter()
        .map(|step| step.execution)
        .collect();
    assert_eq!(executions, [Execution::Sync, Execution::Async]);
}

/// The value execution of each step of a container whose fields are async
/// by default: a sync singleton `vault`, a transient `session` that writes
/// nothing, a transient `note` that says `async = false`, and a transient
/// `transcript` that says `async = false` and lists `session`.
#[rstest]
#[case::following_the_default("session", Execution::Async)]
#[case::saying_async_false("note", Execution::Sync)]
#[case::saying_async_false_but_given_an_async_fresh_value("transcript", Execution::Async)]
#[case::a_sync_singleton("vault", Execution::Sync)]
fn a_default_async_reaches_transients_whose_own_async_false_their_chain_overrides(
    #[case] field: &str,
    #[case] expected: Execution,
) {
    let transient = |name, prerequisites: &[&str], execution| {
        let mut declared = dependency(name, prerequisites);
        declared.lifecycle = Lifecycle::Transient;
        declared.execution = execution;
        declared
    };
    let mut vault = dependency("vault", &[]);
    vault.execution = Execution::Sync.into();
    let mut app = container(vec![
        vault,
        transient("session", &["vault"], FieldSetting::Unwritten),
        transient("note", &[], Execution::Sync.into()),
        transient("transcript", &["session"], Execution::Sync.into()),
    ]);
    app.field_defaults.execution = Some(Execution::Async);

    let plan = plan_container(&app).unwrap();

    assert_eq!(plan.execution, Execution::Sync);
    let step = plan
        .declaration_order
        .iter()
        .find(|step| step.name.as_str() == field)
        .unwrap();
    assert_eq!(step.value_execution, expected);
}

#[test]
fn a_default_fallible_makes_the_plan_fallible() {
    let mut app = container(vec![dependency("db", &[])]);
    app.field_defaults.fallibility = Some(Fallibility::Fallible);

    let plan = plan_container(&app).unwrap();

    assert!(plan.fallibility.is_fallible());
}

/// A transient `session` that names its error, writing the fallibility given.
fn session(fallibility: FieldSetting<Fallibility>) -> DependencyDeclaration<()> {
    let mut session = dependency("session", &[]);
    session.lifecycle = Lifecycle::Transient;
    session.fallibility = fallibility;
    session.error = Some(());
    session
}

fn session_name() -> DependencyName {
    DependencyName::new("session").unwrap()
}

#[rstest]
#[case::a_default_fallible_true(FieldSetting::Unwritten, Some(Fallibility::Fallible), vec![])]
#[case::its_own_fallible_true(Fallibility::Fallible.into(), None, vec![])]
#[case::its_own_fallible_false_beside_a_default_fallible_true(
    Fallibility::Infallible.into(),
    Some(Fallibility::Fallible),
    vec![TypedErrorProblem::SaysInfallible { dependency: session_name() }.into()]
)]
#[case::a_default_fallible_false(
    FieldSetting::Unwritten,
    Some(Fallibility::Infallible),
    vec![TypedErrorProblem::InfallibleByDefault { dependency: session_name() }.into()]
)]
fn a_transient_naming_its_error_is_fallible_by_its_own_setting_or_by_default(
    #[case] fallibility: FieldSetting<Fallibility>,
    #[case] default: Option<Fallibility>,
    #[case] expected: Vec<DomainError>,
) {
    let mut app = container(vec![session(fallibility)]);
    app.field_defaults.fallibility = default;

    let refusals: Vec<_> = plan_container(&app).err().into_iter().flatten().collect();

    assert_eq!(refusals, expected);
}

#[test]
fn a_field_that_cannot_follow_a_default_is_reported_with_the_container_s_other_problems() {
    let mut region = dependency("region", &[]);
    region.construction = Some(Construction::Constructor(Constructor::Default));
    let mut app = container(vec![region, dependency("loop", &["loop"])]);
    app.field_defaults.fallibility = Some(Fallibility::Fallible);

    let errors: Vec<_> = plan_container(&app).unwrap_err().into_iter().collect();

    assert_eq!(
        errors[0],
        BuildProblem::CannotFollowDefault {
            dependency: DependencyName::new("region").unwrap(),
            need: BuildNeed::Fallible,
            from: SettingSource::FieldDefaults,
            build: DefaultBuild::Own,
        }
        .into()
    );
    assert!(matches!(
        errors[1],
        DomainError::Graph(GraphProblem::Cycle { .. })
    ));
    assert_eq!(errors.len(), 2);
}
