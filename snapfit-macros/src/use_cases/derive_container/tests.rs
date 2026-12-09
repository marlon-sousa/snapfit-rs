use super::*;
use rstest::rstest;

use crate::domain::{
    AsyncProblem, Concurrency, ConcurrencySetting, Construction, DependencyDeclaration,
    DomainError, Execution, FeatureProblem, FieldSetting, GraphProblem, Lifecycle, TypeShape,
};
use crate::test_support::{container, dependency, transient};

#[test]
fn a_valid_container_is_planned_in_dependency_order() {
    let declared = container(vec![
        dependency("service", &["db"]),
        dependency("db", &["config"]),
        dependency("config", &[]),
    ]);

    let plan = plan_container(&declared).unwrap();

    let order: Vec<_> = plan
        .construction_order
        .iter()
        .map(|step| step.name.as_str())
        .collect();
    assert_eq!(order, ["config", "db", "service"]);
    assert_eq!(plan.execution, Execution::Sync);
}

#[test]
fn an_async_singleton_makes_the_plan_async() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async.into();
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;

    let declared = container(vec![db, request]);

    let plan = plan_container(&declared).unwrap();

    assert_eq!(plan.execution, Execution::Async);
}

#[test]
fn planned_features_and_graph_errors_are_reported_together() {
    let mut db = dependency("db", &["confog"]);
    db.execution = Execution::Async.into();
    db.construction = Some(Construction::Factory);
    let declared = container(vec![db, dependency("loop", &["loop"])]);

    let errors: Vec<_> = plan_container(&declared).unwrap_err().into_iter().collect();

    assert!(matches!(
        errors[0],
        DomainError::Feature(FeatureProblem::NotYetImplemented(_))
    ));
    assert!(matches!(
        errors[1],
        DomainError::Graph(GraphProblem::UnknownPrerequisites { .. })
    ));
    assert!(matches!(
        errors[2],
        DomainError::Graph(GraphProblem::Cycle { .. })
    ));
    assert_eq!(errors.len(), 3);
}

#[test]
fn a_trait_object_without_a_factory_is_refused_with_its_advice() {
    let mut store = dependency("store", &[]);
    store.shape = TypeShape::TraitObject;

    let refusal: Vec<_> = plan_container(&container(vec![store]))
        .unwrap_err()
        .into_iter()
        .collect();

    assert!(matches!(refusal[..], [DomainError::TraitObject { .. }]));
}

#[test]
fn a_concurrent_build_with_nothing_async_is_refused_beside_the_graph_errors() {
    let mut declared = container(vec![dependency("db", &["confog"])]);
    declared.concurrency = ConcurrencySetting::new(Concurrency::Concurrent, None);

    let errors = plan_container(&declared).unwrap_err();

    let messages: Vec<_> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        messages,
        [
            "concurrent_build = true has nothing to build concurrently, because no field of 'App' is async",
            "unknown dependency 'confog' on field 'db'. You must choose between the dependencies the container can wire: []",
        ]
    );
}

/// `db`, writing `execution`, in a container whose `field_defaults` say
/// `default`, which says `concurrent_build = true`.
fn concurrent_container(
    mut db: DependencyDeclaration<()>,
    execution: FieldSetting<Execution>,
    default: Option<Execution>,
) -> ContainerDeclaration<(), (), (), ()> {
    db.execution = execution;
    let mut declared = container(vec![db]);
    declared.field_defaults.execution = default;
    declared.concurrency = ConcurrencySetting::new(Concurrency::Concurrent, None);
    declared
}

#[rstest]
#[case::written(dependency("db", &[]), FieldSetting::Written(Execution::Async), None)]
#[case::by_field_defaults(dependency("db", &[]), FieldSetting::Unwritten, Some(Execution::Async))]
#[case::written_beside_a_sync_default(
    dependency("db", &[]),
    FieldSetting::Written(Execution::Async),
    Some(Execution::Sync)
)]
#[case::transient_by_field_defaults(
    transient("db", &[]),
    FieldSetting::Unwritten,
    Some(Execution::Async)
)]
fn a_concurrent_build_with_an_async_field_is_planned_concurrent(
    #[case] db: DependencyDeclaration<()>,
    #[case] execution: FieldSetting<Execution>,
    #[case] default: Option<Execution>,
) {
    let declared = concurrent_container(db, execution, default);

    let plan = plan_container(&declared).unwrap();

    assert_eq!(plan.concurrency, Concurrency::Concurrent);
}

#[rstest]
#[case::sync_by_field_defaults(FieldSetting::Unwritten, Some(Execution::Sync))]
#[case::sync_beside_an_async_default(
    FieldSetting::Written(Execution::Sync),
    Some(Execution::Async)
)]
fn a_concurrent_build_whose_fields_all_end_sync_is_refused(
    #[case] execution: FieldSetting<Execution>,
    #[case] default: Option<Execution>,
) {
    let declared = concurrent_container(dependency("db", &[]), execution, default);

    let errors = plan_container(&declared).unwrap_err();

    assert!(matches!(
        errors.iter().collect::<Vec<_>>()[..],
        [DomainError::Async(
            AsyncProblem::NothingToBuildConcurrently(_)
        )]
    ));
}

#[test]
fn a_singleton_another_singleton_reads_directly_or_through_a_transient_is_shared() {
    let declared = container(vec![
        dependency("config", &[]),
        dependency("db", &["config"]),
        transient("cart", &["db"]),
        dependency("checkout", &["cart"]),
        dependency("audit", &[]),
    ]);

    let plan = plan_container(&declared).unwrap();

    let shared: Vec<_> = plan.shared.iter().map(|step| step.name.as_str()).collect();
    assert_eq!(shared, ["config", "db"]);
}

mod field_defaults;
