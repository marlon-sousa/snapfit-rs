use rstest::rstest;

use super::*;
use crate::test_support::{cycle, name, names};

#[test]
fn a_cycle_reads_as_a_sentence_without_arrows() {
    let error = cycle("service_a", &["service_b", "service_c"]);

    assert_eq!(
        error.to_string(),
        "dependency cycle: service_a depends on service_b, which depends on service_c, which depends on service_a"
    );
}

#[test]
fn a_dependency_that_needs_itself_is_named_once() {
    let error = cycle("service_a", &[]);

    assert_eq!(
        error.to_string(),
        "dependency cycle: service_a depends on itself"
    );
}

#[rstest]
#[case::one_unknown_and_two_to_wire(
    &["confog"],
    &["config", "user_service"],
    "unknown dependency 'confog' on field 'db'. You must choose between the dependencies the container can wire: [config, user_service]"
)]
#[case::several_unknown_in_the_plural(
    &["zeta", "alpha"],
    &["config"],
    "unknown dependencies 'zeta, alpha' on field 'db'. You must choose between the dependencies the container can wire: [config]"
)]
#[case::several_unknown_with_nothing_to_wire(
    &["zeta", "alpha"],
    &[],
    "unknown dependencies 'zeta, alpha' on field 'db'. The container has no other field this one can depend on"
)]
#[case::nothing_to_wire_said_in_words(
    &["missing"],
    &[],
    "unknown dependency 'missing' on field 'db'. The container has no other field this one can depend on"
)]
fn an_unknown_prerequisite_offers_what_the_container_can_wire_or_says_it_has_nothing(
    #[case] missing: &[&str],
    #[case] available: &[&str],
    #[case] expected: &str,
) {
    let error = DomainError::Graph(GraphProblem::UnknownPrerequisites {
        dependency: name("db"),
        missing: names(missing),
        available: names(available),
    });

    assert_eq!(error.to_string(), expected);
    assert_eq!(error.subject(), Some(&name("db")));
}

#[test]
fn a_cycle_points_at_where_it_starts() {
    assert_eq!(cycle("a", &["b"]).subject(), Some(&name("a")));
}

#[test]
fn an_error_about_the_whole_container_has_no_subject() {
    let error = DomainError::Declaration(DeclarationProblem::TupleStruct);

    assert_eq!(error.subject(), None);
}

#[test]
fn a_trait_object_is_told_the_factory_method_named_after_its_field() {
    let error = DomainError::TraitObject {
        dependency: name("cache"),
        problem: TraitObjectProblem::WithoutFactory,
    };

    assert_eq!(
        error.to_string(),
        "field 'cache' has a trait-object type, which has no constructor; add build = factory to the field and build it in the build_cache method of the container's factories trait"
    );
}
