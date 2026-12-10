use rstest::rstest;

use super::*;
use crate::domain::{Constructor, Wrapping};
use crate::test_support::variant;

fn constructor() -> Call {
    Call::Constructor {
        constructor: Constructor::New,
        wrapping: Wrapping::None,
    }
}

fn named() -> Implementation<&'static str> {
    Implementation::Named(variant("RemoteVault"))
}

#[rstest]
#[case::a_factory(Call::Factory, Binding::Received, named(), Check::Nothing)]
#[case::a_transient_bound_everywhere(constructor(), Binding::Everything, named(), Check::Closure)]
#[case::a_singleton_naming_its_implementation(constructor(), Binding::Nothing, named(), Check::Let)]
#[case::a_transient_through_a_macro_naming_its_implementation(
    constructor(),
    Binding::ReceivedAndAwaited,
    named(),
    Check::Let
)]
#[case::a_singleton_of_its_own_type(
    constructor(),
    Binding::Nothing,
    Implementation::OfField,
    Check::Nothing
)]
fn a_sync_value_is_checked_in_a_closure_when_bound_everywhere_and_by_a_let_for_an_implementation(
    #[case] call: Call,
    #[case] binding: Binding,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(sync_check(&call, binding, &implementation), expected);
}
