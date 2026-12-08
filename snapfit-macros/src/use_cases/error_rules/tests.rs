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

#[test]
fn an_error_needs_a_fallible_transient_and_a_singleton_is_left_to_the_feature_gate() {
    let cases = [
        (Lifecycle::Transient, Fallibility::Infallible, true),
        (Lifecycle::Transient, Fallibility::Fallible, false),
        (Lifecycle::Singleton, Fallibility::Infallible, false),
        (Lifecycle::Singleton, Fallibility::Fallible, false),
    ];

    for (lifecycle, fallibility, refused) in cases {
        let violations = error_violations(&container(vec![session(lifecycle, fallibility)]));

        let expected: Vec<DomainError> = if refused {
            vec![
                TypedErrorProblem::WithoutFallible {
                    dependency: DependencyName::new("session").unwrap(),
                }
                .into(),
            ]
        } else {
            Vec::new()
        };
        assert_eq!(violations, expected, "{lifecycle:?}, {fallibility:?}");
    }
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
