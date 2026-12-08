use super::*;
use crate::domain::DependencyName;
use crate::test_support::{cycle, name};

/// A result that failed with a cycle through `subject`.
pub(super) fn failed<T>(subject: &str) -> Result<T, DomainErrors> {
    Err(DomainErrors::from(cycle(subject, &[])))
}

pub(super) fn subjects(errors: &DomainErrors) -> Vec<&DependencyName> {
    errors.iter().filter_map(DomainError::subject).collect()
}

#[test]
fn no_errors_is_a_success() {
    assert_eq!(DomainErrors::check(Vec::new()), Ok(()));
}

#[test]
fn collecting_keeps_every_error_of_every_result_in_order() {
    let results = vec![failed("a"), Ok(1), failed("b")];

    let errors = DomainErrors::collect(results).unwrap_err();

    assert_eq!(subjects(&errors), [&name("a"), &name("b")]);
}

#[test]
fn collecting_successes_keeps_every_value() {
    let results: Vec<Result<i32, DomainErrors>> = vec![Ok(1), Ok(2)];

    assert_eq!(DomainErrors::collect(results), Ok(vec![1, 2]));
}

#[test]
fn joining_keeps_the_errors_of_both_results_in_order() {
    let errors = DomainErrors::join(failed::<()>("a"), failed::<()>("b"), |(), ()| ()).unwrap_err();

    assert_eq!(subjects(&errors), [&name("a"), &name("b")]);
}

#[test]
fn joining_makes_the_value_from_both_results_when_neither_failed() {
    let sum = DomainErrors::join(
        Ok::<_, DomainErrors>(1),
        Ok::<_, DomainErrors>(2),
        |one, two| one + two,
    );

    assert_eq!(sum, Ok(3));
}
