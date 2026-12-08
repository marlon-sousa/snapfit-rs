use super::*;
use crate::domain::{
    Construction, Constructor, Fallibility, FunctionName, Introspection, Lifecycle, TypeName,
};
use crate::test_support::{builder, container, dependency, prerequisites};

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

#[test]
fn both_builds_accept_a_transient() {
    let mut cart = dependency("cart", &[]);
    cart.lifecycle = Lifecycle::Transient;
    let container = container(vec![cart]);

    for gate in [FeatureGate::Stable, FeatureGate::Unstable] {
        assert!(gate.refusals(&container).is_empty(), "{gate:?}");
    }
}

#[test]
fn every_build_reports_every_planned_feature() {
    let mut audit = dependency("audit", &[]);
    audit.parent_prerequisites = vec![DependencyName::new("db").unwrap()];
    let mut planned_container = container(vec![audit]);
    planned_container.parent = Some(TypeName::new("Root").unwrap());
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

#[test]
fn an_async_factory_is_planned_on_every_build() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async;
    db.construction = Some(Construction::Factory);
    let async_factory = container(vec![db]);

    assert_eq!(
        features(&FeatureGate::Unstable.refusals(&async_factory)),
        [planned("build = factory on async dependency 'db'")]
    );
    assert_eq!(
        features(&FeatureGate::Stable.refusals(&async_factory)),
        [
            planned("build = factory on async dependency 'db'"),
            unstable("async dependency 'db'"),
        ]
    );
}

#[test]
fn a_builder_passes_both_gates() {
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());
    let container = container(vec![exporter]);

    for gate in [FeatureGate::Stable, FeatureGate::Unstable] {
        assert!(gate.refusals(&container).is_empty(), "{gate:?}");
    }
}

#[test]
fn an_async_builder_is_planned_on_every_build() {
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());
    exporter.execution = Execution::Async;
    let async_builder = container(vec![exporter]);

    assert_eq!(
        features(&FeatureGate::Unstable.refusals(&async_builder)),
        [planned("build = builder on async dependency 'exporter'")]
    );
    assert_eq!(
        features(&FeatureGate::Stable.refusals(&async_builder)),
        [
            planned("build = builder on async dependency 'exporter'"),
            unstable("async dependency 'exporter'"),
        ]
    );
}

#[test]
fn a_fallible_transient_and_a_fallible_singleton_are_accepted_by_every_build() {
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible;
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible;
    let declared = container(vec![config, request]);

    assert!(FeatureGate::Unstable.refusals(&declared).is_empty());
    assert!(FeatureGate::Stable.refusals(&declared).is_empty());
}

#[test]
fn an_error_type_on_a_singleton_is_planned_on_every_build_and_on_a_transient_accepted() {
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible;
    config.error = Some(());
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible;
    request.error = Some(());
    let declared = container(vec![config, request]);

    for gate in [FeatureGate::Stable, FeatureGate::Unstable] {
        assert_eq!(
            features(&gate.refusals(&declared)),
            [planned("error = <Type> on singleton dependency 'config'")],
            "{gate:?}"
        );
    }
}
