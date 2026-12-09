use rstest::rstest;

use super::*;
use crate::domain::{DependencyName, Fallibility, Lifecycle};
use crate::test_support::{container, dependency};

/// `session`, naming an error, with the lifecycle and fallibility given.
fn session(lifecycle: Lifecycle, fallibility: Fallibility) -> DependencyDeclaration<()> {
    let mut session = dependency("session", &[]);
    session.lifecycle = lifecycle;
    session.fallibility = fallibility;
    session.error = Some(());
    session
}

/// The refusal of `session`'s `error` without `fallible = true`.
fn without_fallible() -> Vec<DomainError> {
    vec![
        TypedErrorProblem::WithoutFallible {
            dependency: DependencyName::new("session").unwrap(),
        }
        .into(),
    ]
}

#[rstest]
#[case::infallible_transient(Lifecycle::Transient, Fallibility::Infallible, without_fallible())]
#[case::fallible_transient(Lifecycle::Transient, Fallibility::Fallible, vec![])]
#[case::infallible_singleton(Lifecycle::Singleton, Fallibility::Infallible, vec![])]
#[case::fallible_singleton(Lifecycle::Singleton, Fallibility::Fallible, vec![])]
fn an_error_needs_a_fallible_transient_and_a_singleton_is_left_to_the_feature_gate(
    #[case] lifecycle: Lifecycle,
    #[case] fallibility: Fallibility,
    #[case] expected: Vec<DomainError>,
) {
    let violations = error_violations(&container(vec![session(lifecycle, fallibility)]));
    assert_eq!(violations, expected);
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
        Fallibility::Infallible,
    )]));

    assert_eq!(
        violations[0].to_string(),
        "field 'session' names an error type but cannot fail; add fallible = true, or remove error"
    );
}
