use rstest::rstest;

use super::*;
use crate::domain::{DependencyName, Fallibility, Lifecycle};
use crate::test_support::{container, dependency};

/// `session`, naming an error, with the lifecycle and fallibility given.
fn session(
    lifecycle: Lifecycle,
    fallibility: FieldSetting<Fallibility>,
) -> DependencyDeclaration<()> {
    let mut session = dependency("session", &[]);
    session.lifecycle = lifecycle;
    session.fallibility = fallibility;
    session.error = Some(());
    session
}

fn name() -> DependencyName {
    DependencyName::new("session").unwrap()
}

#[rstest]
#[case::left_out(
    FieldSetting::Unwritten,
    vec![TypedErrorProblem::WithoutFallible { dependency: name() }.into()]
)]
#[case::says_fallible_false(
    Fallibility::Infallible.into(),
    vec![TypedErrorProblem::SaysInfallible { dependency: name() }.into()]
)]
#[case::field_defaults_say_fallible_false(
    FieldSetting::Defaulted(Fallibility::Infallible),
    vec![TypedErrorProblem::InfallibleByDefault { dependency: name() }.into()]
)]
#[case::says_fallible_true(Fallibility::Fallible.into(), vec![])]
#[case::field_defaults_say_fallible_true(FieldSetting::Defaulted(Fallibility::Fallible), vec![])]
fn an_error_needs_a_fallible_transient_and_says_who_made_it_infallible(
    #[case] fallibility: FieldSetting<Fallibility>,
    #[case] expected: Vec<DomainError>,
) {
    let violations = error_violations(&container(vec![session(Lifecycle::Transient, fallibility)]));

    assert_eq!(violations, expected);
}

#[rstest]
fn an_error_on_a_singleton_is_left_to_the_feature_gate(
    #[values(FieldSetting::Unwritten, Fallibility::Fallible.into())] fallibility: FieldSetting<
        Fallibility,
    >,
) {
    let violations = error_violations(&container(vec![session(Lifecycle::Singleton, fallibility)]));

    assert!(violations.is_empty());
}

#[test]
fn a_transient_without_an_error_needs_nothing_beside_it() {
    let mut plain = dependency("session", &[]);
    plain.lifecycle = Lifecycle::Transient;

    assert!(error_violations(&container(vec![plain])).is_empty());
}

#[test]
fn the_refusal_names_the_field_and_says_what_to_write() {
    let violations = error_violations(&container(vec![session(
        Lifecycle::Transient,
        FieldSetting::Unwritten,
    )]));

    assert_eq!(
        violations[0].to_string(),
        "field 'session' names an error type but cannot fail; add fallible = true, or remove error"
    );
}
