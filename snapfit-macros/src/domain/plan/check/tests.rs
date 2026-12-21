use rstest::rstest;

use super::*;
use crate::domain::{Call, Constructor, DependencyName, Fallibility, Lifecycle, Wrapping};

fn step(sync_check: Check, async_check: Check) -> Step<()> {
    let mut step = Step::new(
        DependencyName::new("session").unwrap(),
        (),
        Lifecycle::Transient,
        Execution::Sync,
        Fallibility::Infallible,
        Call::Constructor {
            constructor: Constructor::New,
            wrapping: Wrapping::None,
        },
        Vec::new(),
    );
    step.sync_check = sync_check;
    step.async_check = async_check;
    step
}

#[rstest]
#[case::in_async_code(Execution::Async, Check::AssignedInClosure)]
#[case::in_sync_code(Execution::Sync, Check::Assigned)]
fn a_value_is_checked_as_its_step_says_for_the_code_it_is_built_in(
    #[case] body: Execution,
    #[case] expected: Check,
) {
    assert_eq!(
        step(Check::Assigned, Check::AssignedInClosure).check(body),
        expected
    );
}

#[rstest]
#[case::in_neither(Check::Assigned, Check::AssignedInClosure, false)]
#[case::in_sync_code(Check::AssignedThroughHiddenFunction, Check::AssignedInClosure, true)]
#[case::in_async_code(Check::Nothing, Check::AssignedThroughHiddenFunction, true)]
#[case::in_both(
    Check::AssignedThroughHiddenFunction,
    Check::AssignedThroughHiddenFunction,
    true
)]
fn a_step_needs_its_hidden_function_when_either_of_its_checks_goes_through_it(
    #[case] sync_check: Check,
    #[case] async_check: Check,
    #[case] expected: bool,
) {
    assert_eq!(
        step(sync_check, async_check).checks_through_hidden_function(),
        expected
    );
}
