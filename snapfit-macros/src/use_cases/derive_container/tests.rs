use super::*;
use crate::domain::{
    Construction, DomainError, Execution, FeatureProblem, GraphProblem, Lifecycle, TypeShape,
};
use crate::test_support::{container, dependency};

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

mod field_defaults;
