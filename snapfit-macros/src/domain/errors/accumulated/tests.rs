use super::*;
use crate::domain::DependencyName;
use crate::test_support::{cycle, name};

/// A result that failed with a cycle through `subject`.
fn failed<T>(subject: &str) -> Result<T, DomainErrors> {
    Err(DomainErrors::from(cycle(subject, &[])))
}

fn subjects(errors: &DomainErrors) -> Vec<&DependencyName> {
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
fn both_keeps_the_errors_of_both_sides_in_order() {
    let errors = DomainErrors::both(failed::<()>("a"), failed::<()>("b")).unwrap_err();

    assert_eq!(subjects(&errors), [&name("a"), &name("b")]);
}

#[test]
fn both_gives_both_values_when_neither_failed() {
    let pair = DomainErrors::both(Ok::<_, DomainErrors>(1), Ok::<_, DomainErrors>("two"));

    assert_eq!(pair, Ok((1, "two")));
}

#[test]
fn all_keeps_every_error_in_order_for_three_to_six_results() {
    let ok = Ok::<_, DomainErrors>;
    let three = DomainErrors::all((failed::<()>("a"), ok(2), failed::<()>("c")));
    let four = DomainErrors::all((
        failed::<()>("a"),
        ok(2),
        failed::<()>("c"),
        failed::<()>("d"),
    ));
    let five = DomainErrors::all((ok(1), failed::<()>("b"), ok(3), ok(4), failed::<()>("e")));
    let six = DomainErrors::all((ok(1), ok(2), ok(3), ok(4), ok(5), failed::<()>("f")));

    assert_eq!(subjects(&three.unwrap_err()), [&name("a"), &name("c")]);
    assert_eq!(
        subjects(&four.unwrap_err()),
        [&name("a"), &name("c"), &name("d")]
    );
    assert_eq!(subjects(&five.unwrap_err()), [&name("b"), &name("e")]);
    assert_eq!(subjects(&six.unwrap_err()), [&name("f")]);
}

#[test]
fn all_gives_every_value_flat_in_order_for_three_to_six_results() {
    let ok = Ok::<_, DomainErrors>;

    assert_eq!(DomainErrors::all((ok(1), ok(2), ok(3))), Ok((1, 2, 3)));
    assert_eq!(
        DomainErrors::all((ok(1), ok(2), ok(3), ok(4))),
        Ok((1, 2, 3, 4))
    );
    assert_eq!(
        DomainErrors::all((ok(1), ok(2), ok(3), ok(4), ok(5))),
        Ok((1, 2, 3, 4, 5))
    );
    let values = DomainErrors::all((
        Ok::<_, DomainErrors>(1),
        Ok::<_, DomainErrors>("two"),
        Ok::<_, DomainErrors>(3.0),
        Ok::<_, DomainErrors>('4'),
        Ok::<_, DomainErrors>(5_u8),
        Ok::<_, DomainErrors>([6]),
    ));
    assert_eq!(values, Ok((1, "two", 3.0, '4', 5_u8, [6])));
}
