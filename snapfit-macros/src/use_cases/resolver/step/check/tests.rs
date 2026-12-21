use rstest::rstest;

use super::*;
use crate::domain::{Constructor, Lifecycle, TypeSpelling, Wrapping};
use crate::test_support::variant;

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
#[case::a_factory_bound_to_nothing(
    Call::Factory,
    Binding::Nothing,
    TypeSpelling::Written,
    named(),
    Check::Nothing
)]
#[case::a_singleton_built_by_default(
    default(),
    Binding::Nothing,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::Nothing
)]
#[case::a_singleton_of_its_own_type(
    constructor(),
    Binding::Nothing,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::Assigned
)]
#[case::a_singleton_naming_its_implementation(
    constructor(),
    Binding::Nothing,
    TypeSpelling::Written,
    named(),
    Check::Assigned
)]
#[case::a_transient_bound_everywhere_of_its_own_type(
    constructor(),
    Binding::Everything,
    TypeSpelling::Written,
    Implementation::OfField,
    Check::AssignedInClosure
)]
#[case::a_transient_bound_everywhere_naming_its_implementation(
    constructor(),
    Binding::Everything,
    TypeSpelling::Written,
    named(),
    Check::AssignedInClosure
)]
#[case::a_transient_through_a_macro_of_its_own_type(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::ThroughMacro,
    Implementation::OfField,
    Check::AssignedInClosure
)]
#[case::a_transient_of_an_impl_trait_naming_its_implementation(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::Unnameable,
    named(),
    Check::AssignedInClosure
)]
#[case::a_transient_of_an_impl_trait_of_its_own_type(
    constructor(),
    Binding::ReceivedAndAwaited,
    TypeSpelling::Unnameable,
    Implementation::OfField,
    Check::Nothing
)]
fn a_sync_value_is_assigned_for_a_singleton_and_in_a_closure_for_a_transient_unless_its_call_types_it_or_it_would_name_an_impl_trait(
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
#[case::a_factory(Call::Factory, TypeSpelling::Written, named(), Check::Nothing)]
#[case::a_default(default(), TypeSpelling::Written, named(), Check::Nothing)]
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
fn an_async_value_is_assigned_in_a_closure_unless_its_call_types_it_or_it_would_name_an_impl_trait(
    #[case] call: Call,
    #[case] spelling: TypeSpelling,
    #[case] implementation: Implementation<&'static str>,
    #[case] expected: Check,
) {
    assert_eq!(async_check(&call, spelling, &implementation), expected);
}

#[rstest]
#[case::a_transient_through_a_type_macro(
    Lifecycle::Transient,
    TypeSpelling::ThroughMacro,
    Check::AssignedInClosure,
    CheckedType::ThroughHiddenFunction
)]
#[case::a_transient_written_out(
    Lifecycle::Transient,
    TypeSpelling::Written,
    Check::AssignedInClosure,
    CheckedType::Written
)]
#[case::an_unchecked_transient_through_a_type_macro(
    Lifecycle::Transient,
    TypeSpelling::ThroughMacro,
    Check::Nothing,
    CheckedType::Written
)]
#[case::a_transient_holding_an_impl_trait(
    Lifecycle::Transient,
    TypeSpelling::Unnameable,
    Check::AssignedInClosure,
    CheckedType::Written
)]
#[case::a_singleton_through_a_type_macro(
    Lifecycle::Singleton,
    TypeSpelling::ThroughMacro,
    Check::Assigned,
    CheckedType::Written
)]
#[case::an_async_singleton_through_a_type_macro(
    Lifecycle::Singleton,
    TypeSpelling::ThroughMacro,
    Check::AssignedInClosure,
    CheckedType::Written
)]
fn only_a_checked_transient_whose_built_type_holds_a_type_macro_names_it_through_the_hidden_function(
    #[case] lifecycle: Lifecycle,
    #[case] spelling: TypeSpelling,
    #[case] check: Check,
    #[case] expected: CheckedType,
) {
    assert_eq!(checked_type(lifecycle, spelling, check), expected);
}
