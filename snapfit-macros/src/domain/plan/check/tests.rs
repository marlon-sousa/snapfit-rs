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
