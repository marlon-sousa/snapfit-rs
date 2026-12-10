use rstest::rstest;

use super::*;
use crate::domain::{Call, Constructor, DependencyName, Fallibility, Lifecycle, Wrapping};

fn step(call: Call, sync_check: Check) -> Step<()> {
    let mut step = Step::new(
        DependencyName::new("session").unwrap(),
        (),
        Lifecycle::Transient,
        Execution::Sync,
        Fallibility::Infallible,
        call,
        Vec::new(),
    );
    step.sync_check = sync_check;
    step
}

fn constructor() -> Call {
    Call::Constructor {
        constructor: Constructor::New,
        wrapping: Wrapping::None,
    }
}

#[rstest]
#[case::a_factory_in_async_code(Call::Factory, Check::Closure, Execution::Async, Check::Nothing)]
#[case::a_factory_in_sync_code(Call::Factory, Check::Closure, Execution::Sync, Check::Nothing)]
#[case::a_call_in_async_code(constructor(), Check::Nothing, Execution::Async, Check::Closure)]
#[case::a_call_in_sync_code_checked_by_a_let(
    constructor(),
    Check::Let,
    Execution::Sync,
    Check::Let
)]
#[case::a_call_in_sync_code_unchecked(
    constructor(),
    Check::Nothing,
    Execution::Sync,
    Check::Nothing
)]
#[case::a_call_in_sync_code_checked_in_a_closure(
    constructor(),
    Check::Closure,
    Execution::Sync,
    Check::Closure
)]
fn a_value_is_checked_in_a_closure_in_async_code_and_as_its_step_says_elsewhere(
    #[case] call: Call,
    #[case] sync_check: Check,
    #[case] body: Execution,
    #[case] expected: Check,
) {
    assert_eq!(step(call, sync_check).check(body), expected);
}
