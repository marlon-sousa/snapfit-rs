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
#[case::a_factory(Call::Factory, Binding::Received, named(), Check::Nothing)]
#[case::a_factory_bound_to_nothing(Call::Factory, Binding::Nothing, named(), Check::Nothing)]
#[case::a_transient_bound_everywhere_of_its_own_type(
    constructor(),
    Binding::Everything,
    Implementation::OfField,
    Check::Closure
)]
#[case::a_transient_bound_everywhere_naming_its_implementation(
    constructor(),
    Binding::Everything,
    named(),
    Check::AssignedInClosure
)]
#[case::a_singleton_naming_its_implementation(
    constructor(),
    Binding::Nothing,
    named(),
    Check::Assigned
)]
#[case::a_transient_through_a_macro_or_of_an_impl_trait_naming_its_implementation(
    constructor(),
    Binding::ReceivedAndAwaited,
    named(),
    Check::AssignedInClosure
)]
#[case::a_transient_through_a_macro_or_of_an_impl_trait_of_its_own_type(
    constructor(),
    Binding::ReceivedAndAwaited,
    Implementation::OfField,
    Check::Nothing
)]
#[case::a_singleton_of_its_own_type(
    constructor(),
    Binding::Nothing,
    Implementation::OfField,
    Check::Nothing
)]
fn a_sync_value_is_checked_in_a_closure_for_a_transient_bound_everywhere_or_naming_its_implementation_by_an_assignment_for_a_singleton_and_else_not(
    #[case] call: Call,
    #[case] binding: Binding,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(sync_check(&call, binding, &implementation), expected);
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
    Check::AssignedInClosure
)]
#[case::a_call_naming_its_implementation(
    constructor(),
    Execution::Sync,
    TypeSpelling::Written,
    named(),
    Check::AssignedInClosure
)]
#[case::an_awaited_call_of_an_impl_trait_naming_its_implementation(
    constructor(),
    Execution::Async,
    TypeSpelling::Unnameable,
    named(),
    Check::AssignedInClosure
)]
#[case::an_awaited_call_of_its_own_type(
    constructor(),
    Execution::Async,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::Nothing
)]
#[case::an_awaited_call_of_an_impl_trait(
    constructor(),
    Execution::Async,
    TypeSpelling::Unnameable,
    Implementation::OfField,
    Check::Nothing
)]
#[case::an_awaited_call_through_a_macro(
    constructor(),
    Execution::Async,
    TypeSpelling::ThroughMacro,
    Implementation::OfField,
    Check::Nothing
)]
#[case::an_awaited_call_naming_its_implementation(
    constructor(),
    Execution::Async,
    TypeSpelling::Written,
    named(),
    Check::AssignedInClosure
)]
#[case::an_awaited_call_through_a_macro_naming_its_implementation(
    constructor(),
    Execution::Async,
    TypeSpelling::ThroughMacro,
    named(),
    Check::AssignedInClosure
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
