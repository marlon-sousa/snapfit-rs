use super::*;
use crate::domain::{
    Construction, Constructor, FunctionName, Introspection, Lifecycle, ParentSetting, TypeName,
};
use crate::test_support::{container, dependency, prerequisites};

mod construction;

fn features(errors: &[DomainError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

fn planned(feature: &str) -> String {
    format!("{feature} is planned for a future version of snapfit and is not implemented yet")
}

#[test]
fn singletons_built_by_a_constructor_are_accepted() {
    let mut db = dependency("db", &[]);
    db.prerequisites = prerequisites(&["config"]);
    db.construction = Some(Construction::Constructor(Constructor::Named(
        FunctionName::new("connect").unwrap(),
    )));
    let container = container(vec![dependency("config", &[]), db]);

    assert!(planned_refusals(&container).is_empty());
}

#[test]
fn an_async_singleton_and_an_async_transient_are_accepted() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async.into();
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.execution = Execution::Async.into();

    assert!(planned_refusals(&container(vec![db, request])).is_empty());
}

#[test]
fn a_transient_is_accepted() {
    let mut cart = dependency("cart", &[]);
    cart.lifecycle = Lifecycle::Transient;

    assert!(planned_refusals(&container(vec![cart])).is_empty());
}

#[test]
fn every_planned_feature_is_reported_in_declaration_order() {
    let mut audit = dependency("audit", &[]);
    audit.parent_prerequisites = vec![DependencyName::new("db").unwrap()];
    let mut planned_container = container(vec![audit]);
    planned_container.parent = Some(ParentSetting::Named(TypeName::new("Root").unwrap()));
    planned_container.introspection = Introspection::On;

    assert_eq!(
        features(&planned_refusals(&planned_container)),
        [
            planned("#[container(parent = ...)]"),
            planned("#[container(introspection = true)]"),
            planned("parent dependency 'parent(db)' on dependency 'audit'"),
        ]
    );
}

#[test]
fn a_parent_written_with_no_value_is_refused_as_planned() {
    let mut bare_parent = container(vec![dependency("clock", &[])]);
    bare_parent.parent = Some(ParentSetting::Bare);

    assert_eq!(
        features(&planned_refusals(&bare_parent)),
        [planned("#[container(parent = ...)]")]
    );
}

#[test]
fn a_refusal_points_at_the_field_that_uses_the_feature() {
    let mut cart = dependency("cart", &[]);
    cart.parent_prerequisites = vec![DependencyName::new("db").unwrap()];

    let refusals = planned_refusals(&container(vec![cart]));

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
        features(&planned_refusals(&generic)),
        [planned("generic parameters on container 'App'")]
    );
}
