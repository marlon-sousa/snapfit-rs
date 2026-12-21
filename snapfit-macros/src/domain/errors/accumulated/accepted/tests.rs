//! Tests: a value read with the problems that leave it usable.

use super::Accepted;
use crate::domain::{DeclarationProblem, DomainError, DomainErrors};

fn first() -> DomainError {
    DeclarationProblem::TupleStruct.into()
}

fn second() -> DomainError {
    DeclarationProblem::MultipleContainerAttributes.into()
}

fn third() -> DomainError {
    DeclarationProblem::BlankName { label: "name" }.into()
}

#[test]
fn a_value_read_keeps_its_refusals_for_later() {
    let accepted = Accepted::of(Ok(3), vec![first()]).unwrap();
    assert_eq!(accepted, Accepted::new(3, vec![first()]));
    assert_eq!(accepted.finish(), Err(DomainErrors::from(first())));
}

#[test]
fn a_value_that_does_not_read_is_refused_before_the_refusals_found_beside_it() {
    let refused = Accepted::<u8>::of(Err(first().into()), vec![second()]).unwrap_err();
    assert_eq!(refused, DomainErrors::new(first(), vec![second()]));
}

#[test]
fn a_value_read_after_a_refusal_keeps_it_for_later() {
    let accepted = Accepted::after(Some(first()), Ok(3));
    assert_eq!(accepted, Ok(Accepted::new(3, vec![first()])));
}

#[test]
fn a_value_that_does_not_read_after_a_refusal_gives_the_refusal_first() {
    let refused = Accepted::<u8>::after(
        Some(first()),
        Err(DomainErrors::new(second(), vec![third()])),
    );
    assert_eq!(
        refused,
        Err(DomainErrors::new(first(), vec![second(), third()]))
    );
}

#[test]
fn a_value_with_no_refusal_before_it_is_read_as_itself() {
    assert_eq!(
        Accepted::after(None, Ok(3)),
        Ok(Accepted::new(3, Vec::new()))
    );
    let errors = DomainErrors::from(second());
    assert_eq!(
        Accepted::<u8>::after(None, Err(errors.clone())),
        Err(errors)
    );
}

#[test]
fn a_value_read_is_kept_as_some_with_its_refusals() {
    let read = Accepted::transposed(Some(Accepted::new(3, vec![first()])));
    assert_eq!(read, Accepted::new(Some(3), vec![first()]));
}

#[test]
fn nothing_read_is_kept_as_none_with_no_refusal() {
    assert_eq!(
        Accepted::<Option<u8>>::transposed(None),
        Accepted::new(None, Vec::new())
    );
}

#[test]
fn a_value_with_nothing_refused_finishes_as_itself() {
    assert_eq!(Accepted::new(3, Vec::new()).finish(), Ok(3));
}

#[test]
fn a_read_value_keeps_its_own_refusals_before_those_found_beside_it() {
    let read = Accepted::beside(Ok(Accepted::new(3, vec![first()])), vec![second()]);
    assert_eq!(read, Ok(Accepted::new(3, vec![first(), second()])));
    assert_eq!(Accepted::problems(read), [first(), second()]);
}

#[test]
fn a_value_not_read_gives_its_errors_before_the_refusals_found_beside_it() {
    let read = Accepted::<u8>::beside(Err(first().into()), vec![second()]);
    assert_eq!(Accepted::problems(read), [first(), second()]);
}

#[test]
fn joined_values_keep_the_refusals_of_both() {
    let joined = Accepted::join(
        Ok(Accepted::new(1, vec![first()])),
        Ok(Accepted::new(2, vec![second()])),
        |a: u8, b: u8| a + b,
    );
    assert_eq!(joined, Ok(Accepted::new(3, vec![first(), second()])));
}

#[test]
fn a_join_that_fails_gives_the_errors_of_both_then_every_refusal() {
    let joined = Accepted::join(
        Ok(Accepted::new(1, vec![third()])),
        Err::<Accepted<u8>, _>(DomainErrors::new(first(), vec![second()])),
        |a: u8, b: u8| a + b,
    );
    assert_eq!(Accepted::problems(joined), [first(), second(), third()]);
}

#[test]
fn a_value_blocked_gives_every_problem_then_the_blocking_one() {
    let read = Ok(Accepted::new(3, vec![first()]));
    assert_eq!(
        Accepted::blocked_by(read, second()),
        DomainErrors::new(first(), vec![second()])
    );
    let unread = Accepted::<u8>::beside(Err(first().into()), vec![second()]);
    assert_eq!(
        Accepted::blocked_by(unread, third()),
        DomainErrors::new(first(), vec![second(), third()])
    );
}
