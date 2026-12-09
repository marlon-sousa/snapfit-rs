use rstest::rstest;

use super::*;
use crate::domain::{
    Construction, Constructor, FunctionName, Introspection, Lifecycle, ParentSetting, TypeName,
};
use crate::test_support::{container, dependency, prerequisites};

mod construction;

fn features(errors: &[DomainError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

fn unstable(feature: &str) -> String {
    format!(
        "{feature} is unstable in this version of snapfit; enable the `unstable` feature of the `snapfit` crate to use it"
    )
}

fn planned(feature: &str) -> String {
    format!("{feature} is planned for a future version of snapfit and is not implemented yet")
}

#[test]
fn stable_singletons_pass_both_gates() {
    let mut db = dependency("db", &[]);
    db.prerequisites = prerequisites(&["config"]);
    db.construction = Some(Construction::Constructor(Constructor::Named(
        FunctionName::new("connect").unwrap(),
    )));
    let container = container(vec![dependency("config", &[]), db]);

    assert!(FeatureGate::Stable.refusals(&container).is_empty());
    assert!(FeatureGate::Unstable.refusals(&container).is_empty());
}

#[test]
fn a_stable_build_reports_every_unstable_feature_in_declaration_order() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async;
    let mut async_mode = container(vec![db]);
    async_mode.mode = Some(Execution::Async);

    assert_eq!(
        features(&FeatureGate::Stable.refusals(&async_mode)),
        [
            unstable("#[container(mode = \"async\")]"),
            unstable("async dependency 'db'"),
        ]
    );
    assert!(FeatureGate::Unstable.refusals(&async_mode).is_empty());
}

#[rstest]
fn both_builds_accept_a_transient(
    #[values(FeatureGate::Stable, FeatureGate::Unstable)] gate: FeatureGate,
) {
    let mut cart = dependency("cart", &[]);
    cart.lifecycle = Lifecycle::Transient;
    let container = container(vec![cart]);

    assert!(gate.refusals(&container).is_empty());
}

#[test]
fn a_stable_build_does_not_offer_the_unstable_feature_for_an_async_transient() {
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.execution = Execution::Async;
    let container = container(vec![request]);

    assert!(FeatureGate::Stable.refusals(&container).is_empty());
}

#[test]
fn every_build_reports_every_planned_feature() {
    let mut audit = dependency("audit", &[]);
    audit.parent_prerequisites = vec![DependencyName::new("db").unwrap()];
    let mut planned_container = container(vec![audit]);
    planned_container.parent = Some(ParentSetting::Named(TypeName::new("Root").unwrap()));
    planned_container.introspection = Introspection::On;

    let expected = [
        planned("#[container(parent = ...)]"),
        planned("#[container(introspection = true)]"),
        planned("parent dependency 'parent(db)' on dependency 'audit'"),
    ];
    assert_eq!(
        features(&FeatureGate::Stable.refusals(&planned_container)),
        expected
    );
    assert_eq!(
        features(&FeatureGate::Unstable.refusals(&planned_container)),
        expected
    );
}

#[test]
fn a_parent_written_with_no_value_is_refused_as_planned() {
    let mut bare_parent = container(vec![dependency("clock", &[])]);
    bare_parent.parent = Some(ParentSetting::Bare);

    assert_eq!(
        features(&FeatureGate::Stable.refusals(&bare_parent)),
        [planned("#[container(parent = ...)]")]
    );
}

#[test]
fn a_refusal_points_at_the_field_that_uses_the_feature() {
    let mut cart = dependency("cart", &[]);
    cart.execution = Execution::Async;

    let refusals = FeatureGate::Stable.refusals(&container(vec![cart]));

    assert_eq!(
        refusals[0].subject(),
        Some(&DependencyName::new("cart").unwrap())
    );
}

#[test]
fn a_generic_container_is_planned_and_named() {
    let mut generic = container(vec![dependency("store", &[])]);
    generic.type_parameters = crate::domain::TypeParameters::Declared;

    assert_eq!(
        features(&FeatureGate::Unstable.refusals(&generic)),
        [planned("generic parameters on container 'App'")]
    );
}
