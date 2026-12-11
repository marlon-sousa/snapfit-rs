use rstest::rstest;

use super::*;
use crate::domain::{Constructor, TypeSpelling, Wrapping};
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
#[case::a_factory(
    Call::Factory,
    Binding::Received,
    TypeSpelling::Written,
    named(),
    Check::Nothing
)]
#[case::a_transient_bound_everywhere(
    constructor(),
    Binding::Everything,
    TypeSpelling::Written,
    named(),
    Check::Closure
)]
#[case::a_singleton_naming_its_implementation(
    constructor(),
    Binding::Nothing,
    TypeSpelling::Written,
    named(),
    Check::Let
)]
#[case::a_transient_through_a_macro_naming_its_implementation(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::ThroughMacro,
    named(),
    Check::Let
)]
#[case::an_impl_trait_transient_naming_its_implementation(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::Unnameable,
    named(),
    Check::Closure
)]
#[case::an_impl_trait_transient_of_its_own_type(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::Unnameable,
    Implementation::OfField,
    Check::Nothing
)]
#[case::a_singleton_of_its_own_type(
    constructor(),
    Binding::Nothing,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::Nothing
)]
fn a_sync_value_is_checked_in_a_closure_where_async_code_needs_one_and_by_a_let_for_an_implementation(
    #[case] call: Call,
    #[case] binding: Binding,
    #[case] spelling: TypeSpelling,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(
        sync_check(&call, binding, spelling, &implementation),
        expected
    );
}

#[rstest]
#[case::a_factory(
    Call::Factory,
    Execution::Sync,
    TypeSpelling::Written,
    named(),
    Check::Nothing
)]
#[case::a_call(
    constructor(),
    Execution::Sync,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::Closure
)]
#[case::a_call_through_a_macro(
    constructor(),
    Execution::Sync,
    TypeSpelling::ThroughMacro,
    Implementation::OfField,
    Check::Closure
)]
#[case::a_call_of_an_impl_trait(
    constructor(),
    Execution::Sync,
    TypeSpelling::Unnameable,
    Implementation::OfField,
    Check::Nothing
)]
#[case::a_call_of_an_impl_trait_naming_its_implementation(
    constructor(),
    Execution::Sync,
    TypeSpelling::Unnameable,
    named(),
    Check::Closure
)]
#[case::an_awaited_call_of_an_impl_trait_naming_its_implementation(
    constructor(),
    Execution::Async,
    TypeSpelling::Unnameable,
    named(),
    Check::Closure
)]
#[case::an_awaited_call_of_its_own_type(
    constructor(),
    Execution::Async,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::Nothing
)]
#[case::an_awaited_call_naming_its_implementation(
    constructor(),
    Execution::Async,
    TypeSpelling::Written,
    named(),
    Check::Closure
)]
#[case::an_awaited_call_through_a_macro_naming_its_implementation(
    constructor(),
    Execution::Async,
    TypeSpelling::ThroughMacro,
    named(),
    Check::Closure
)]
#[case::an_awaited_factory(
    Call::Factory,
    Execution::Async,
    TypeSpelling::Written,
    named(),
    Check::Nothing
)]
fn an_async_value_is_checked_in_a_closure_unless_a_factory_builds_it_or_its_field_names_no_implementation_and_holds_an_impl_trait_or_pins_what_is_awaited(
    #[case] call: Call,
    #[case] execution: Execution,
    #[case] spelling: TypeSpelling,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(
        async_check(&call, execution, spelling, &implementation),
        expected
    );
}
