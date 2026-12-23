use rstest::rstest;

use super::*;
use crate::domain::Wrapping;

fn constructor() -> Call {
    Call::Constructor {
        constructor: Constructor::New,
        wrapping: Wrapping::None,
    }
}

fn default() -> Call {
    Call::Constructor {
        constructor: Constructor::Default,
        wrapping: Wrapping::None,
    }
}

#[rstest]
#[case::a_factory(
    Call::Factory,
    Binding::Received,
    TypeSpelling::Written,
    Check::Nothing
)]
#[case::a_factory_bound_to_nothing(
    Call::Factory,
    Binding::Nothing,
    TypeSpelling::Written,
    Check::Nothing
)]
#[case::a_singleton_built_by_default(
    default(),
    Binding::Nothing,
    TypeSpelling::Written,
    Check::Nothing
)]
#[case::a_singleton(
    constructor(),
    Binding::Nothing,
    TypeSpelling::Written,
    Check::Assigned
)]
#[case::a_singleton_through_a_macro(
    constructor(),
    Binding::Nothing,
    TypeSpelling::ThroughMacro,
    Check::Assigned
)]
#[case::a_transient_bound_everywhere(
    constructor(),
    Binding::Everything,
    TypeSpelling::Written,
    Check::AssignedInClosure
)]
#[case::a_transient_through_a_macro(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::ThroughMacro,
    Check::AssignedThroughHiddenFunction
)]
#[case::a_transient_through_a_macro_bound_everywhere(
    constructor(),
    Binding::Everything,
    TypeSpelling::ThroughMacro,
    Check::AssignedThroughHiddenFunction
)]
#[case::a_transient_of_an_impl_trait(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::Unnameable,
    Check::Nothing
)]
fn a_sync_value_is_assigned_for_a_singleton_and_in_a_closure_for_a_transient_through_the_hidden_function_for_a_type_macro_unless_its_call_types_it_or_it_would_name_an_impl_trait(
    #[case] call: Call,
    #[case] binding: Binding,
    #[case] built: TypeSpelling,
    #[case] expected: Check,
) {
    assert_eq!(sync_check(&call, binding, built), expected);
}

#[rstest]
#[case::a_factory(
    Call::Factory,
    Binding::Received,
    TypeSpelling::Written,
    Check::Nothing
)]
#[case::a_call_of_default(
    default(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::ThroughMacro,
    Check::Nothing
)]
#[case::a_transient_written_out(
    constructor(),
    Binding::Everything,
    TypeSpelling::Written,
    Check::AssignedInClosure
)]
#[case::a_transient_through_a_macro(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::ThroughMacro,
    Check::AssignedThroughHiddenFunction
)]
#[case::a_transient_through_a_macro_bound_everywhere(
    constructor(),
    Binding::Everything,
    TypeSpelling::ThroughMacro,
    Check::AssignedThroughHiddenFunction
)]
#[case::a_singleton_through_a_macro(
    constructor(),
    Binding::Nothing,
    TypeSpelling::ThroughMacro,
    Check::AssignedInClosure
)]
#[case::a_transient_of_an_impl_trait(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::Unnameable,
    Check::Nothing
)]
fn an_async_value_is_assigned_in_a_closure_through_the_hidden_function_for_a_transient_of_a_type_macro_unless_its_call_types_it_or_it_would_name_an_impl_trait(
    #[case] call: Call,
    #[case] binding: Binding,
    #[case] built: TypeSpelling,
    #[case] expected: Check,
) {
    assert_eq!(async_check(&call, binding, built), expected);
}
