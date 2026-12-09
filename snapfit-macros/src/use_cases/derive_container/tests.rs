use rstest::rstest;

use super::*;
use crate::domain::{
    AsyncProblem, DomainError, Execution, FeatureProblem, GraphProblem, TypeShape,
};
use crate::test_support::{container, dependency};

#[test]
fn a_valid_container_is_planned_in_dependency_order() {
    let declared = container(vec![
        dependency("service", &["db"]),
        dependency("db", &["config"]),
        dependency("config", &[]),
    ]);

    let plan = plan_container(&declared, FeatureGate::Stable).unwrap();

    let order: Vec<_> = plan
        .construction_order
        .iter()
        .map(|step| step.name.as_str())
        .collect();
    assert_eq!(order, ["config", "db", "service"]);
    assert_eq!(plan.execution, Execution::Sync);
}

#[test]
fn an_async_dependency_makes_the_plan_async() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async;

    let declared = container(vec![db]);

    let plan = plan_container(&declared, FeatureGate::Unstable).unwrap();

    assert_eq!(plan.execution, Execution::Async);
}

#[test]
fn refusals_mode_errors_and_graph_errors_are_reported_together() {
    let mut db = dependency("db", &["confog"]);
    db.execution = Execution::Async;
    let mut declared = container(vec![db, dependency("loop", &["loop"])]);
    declared.mode = Some(Execution::Sync);

    let errors: Vec<_> = plan_container(&declared, FeatureGate::Stable)
        .unwrap_err()
        .into_iter()
        .collect();

    assert!(matches!(
        errors[0],
        DomainError::Feature(FeatureProblem::RequiresUnstable(_))
    ));
    assert!(matches!(
        errors[1],
        DomainError::Async(AsyncProblem::InSyncContainer(_))
    ));
    assert!(matches!(
        errors[2],
        DomainError::Graph(GraphProblem::UnknownPrerequisites { .. })
    ));
    assert!(matches!(
        errors[3],
        DomainError::Graph(GraphProblem::Cycle { .. })
    ));
    assert_eq!(errors.len(), 4);
}

#[rstest]
fn both_builds_refuse_a_trait_object_without_a_factory_with_the_same_advice(
    #[values(FeatureGate::Stable, FeatureGate::Unstable)] gate: FeatureGate,
) {
    let mut store = dependency("store", &[]);
    store.shape = TypeShape::TraitObject;
    let refusal: Vec<_> = plan_container(&container(vec![store]), gate)
        .unwrap_err()
        .into_iter()
        .collect();

    assert!(matches!(refusal[..], [DomainError::TraitObject { .. }]));
}
