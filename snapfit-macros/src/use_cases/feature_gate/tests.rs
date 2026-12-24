use rstest::rstest;

use super::*;
use crate::domain::{
    Construction, Constructor, Execution, Fallibility, FunctionName, Introspection, Lifecycle,
    ParentSetting, PlannedPositions, SettingPlace, TypeName,
};
use crate::test_support::{builder, container, dependency, prerequisites};

mod construction;

fn features(errors: &[DomainError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

fn planned(feature: &str) -> String {
    format!("{feature} is planned for a future version of snapfit and is not implemented yet")
}

#[rstest]
#[case::singletons_built_by_a_constructor({
    let mut db = dependency("db", &[]);
    db.prerequisites = prerequisites(&["config"]);
    db.construction = Some(Construction::Constructor(Constructor::Named(
        FunctionName::new("connect").unwrap(),
    )));
    container(vec![dependency("config", &[]), db])
})]
#[case::an_async_singleton_and_an_async_transient({
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async.into();
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.execution = Execution::Async.into();
    container(vec![db, request])
})]
#[case::a_transient({
    let mut cart = dependency("cart", &[]);
    cart.lifecycle = Lifecycle::Transient;
    container(vec![cart])
})]
#[case::a_builder({
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());
    container(vec![exporter])
})]
#[case::a_fallible_transient_and_a_fallible_singleton({
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible.into();
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible.into();
    container(vec![config, request])
})]
fn a_declaration_that_uses_no_planned_feature_is_accepted(
    #[case] declared: ContainerDeclaration<(), ()>,
) {
    assert!(planned_refusals(&declared).is_empty());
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

#[rstest]
#[case::at_each_setting_when_its_place_is_known(Some(1), Some(0))]
#[case::at_the_container_when_its_place_is_unknown(None, None)]
fn a_planned_setting_is_refused(
    #[case] parent: Option<usize>,
    #[case] introspection: Option<usize>,
) {
    let mut declared = container(vec![dependency("clock", &[])]);
    declared.parent = Some(ParentSetting::Bare);
    declared.introspection = Introspection::On;
    declared.planned_positions = PlannedPositions::new(
        parent.map(SettingPosition::new),
        introspection.map(SettingPosition::new),
    );

    let places: Vec<_> = planned_refusals(&declared)
        .iter()
        .map(DomainError::setting_place)
        .collect();
    let at = |index| SettingPlace::Container(SettingPosition::new(index));
    assert_eq!(places, [parent.map(at), introspection.map(at)]);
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
