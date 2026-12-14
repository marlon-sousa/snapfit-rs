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
    Check::AssignedInClosure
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
    Check::Assigned
)]
fn a_sync_value_is_assigned_in_a_closure_for_a_transient_bound_everywhere_or_naming_its_implementation_assigned_for_a_singleton_and_else_not_checked(
    #[case] call: Call,
    #[case] binding: Binding,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(sync_check(&call, binding, &implementation), expected);
}

#[rstest]
#[case::a_factory(Call::Factory, TypeSpelling::Written, named(), Check::Nothing)]
#[case::a_call(
    constructor(),
    TypeSpelling::Written,
    Implementation::OfField,
    Check::AssignedInClosure
)]
#[case::a_call_through_a_macro(
    constructor(),
    TypeSpelling::ThroughMacro,
    Implementation::OfField,
    Check::AssignedInClosure
)]
#[case::a_call_of_an_impl_trait(
    constructor(),
    TypeSpelling::Unnameable,
    Implementation::OfField,
    Check::Nothing
)]
#[case::a_call_of_an_impl_trait_naming_its_implementation(
    constructor(),
    TypeSpelling::Unnameable,
    named(),
    Check::AssignedInClosure
)]
#[case::a_call_naming_its_implementation(
    constructor(),
    TypeSpelling::Written,
    named(),
    Check::AssignedInClosure
)]
fn an_async_value_is_assigned_in_a_closure_unless_a_factory_builds_it_or_it_would_name_an_impl_trait(
    #[case] call: Call,
    #[case] spelling: TypeSpelling,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(async_check(&call, spelling, &implementation), expected);
}
