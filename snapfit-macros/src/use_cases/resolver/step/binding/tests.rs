use rstest::rstest;

use super::*;
use crate::domain::{Constructor, Wrapping};
use crate::test_support::builder_methods;

fn constructor() -> Call {
    Call::Constructor {
        constructor: Constructor::New,
        wrapping: Wrapping::None,
    }
}

fn builder() -> Call {
    Call::Builder {
        methods: builder_methods(),
        wrapping: Wrapping::None,
    }
}

#[rstest]
#[case::a_singleton(
    Lifecycle::Singleton,
    constructor(),
    TypeSpelling::Written,
    Binding::Nothing
)]
#[case::a_singleton_through_a_macro(
    Lifecycle::Singleton,
    constructor(),
    TypeSpelling::ThroughMacro,
    Binding::Nothing
)]
#[case::a_factory_transient(
    Lifecycle::Transient,
    Call::Factory,
    TypeSpelling::Written,
    Binding::Received
)]
#[case::a_constructed_transient(
    Lifecycle::Transient,
    constructor(),
    TypeSpelling::Written,
    Binding::Everything
)]
#[case::a_built_transient(
    Lifecycle::Transient,
    builder(),
    TypeSpelling::Written,
    Binding::Everything
)]
#[case::a_transient_through_a_macro(
    Lifecycle::Transient,
    constructor(),
    TypeSpelling::ThroughMacro,
    Binding::ReceivedAndAwaited
)]
#[case::a_factory_transient_through_a_macro(
    Lifecycle::Transient,
    Call::Factory,
    TypeSpelling::ThroughMacro,
    Binding::Received
)]
#[case::a_built_transient_through_a_macro(
    Lifecycle::Transient,
    builder(),
    TypeSpelling::ThroughMacro,
    Binding::ReceivedAndAwaited
)]
#[case::a_transient_of_an_impl_trait(
    Lifecycle::Transient,
    constructor(),
    TypeSpelling::Unnameable,
    Binding::ReceivedAndAwaited
)]
fn every_transient_binds_what_a_place_would_report_again_and_a_singleton_nothing(
    #[case] lifecycle: Lifecycle,
    #[case] call: Call,
    #[case] spelling: TypeSpelling,
    #[case] expected: Binding,
) {
    assert_eq!(binding(lifecycle, &call, spelling), expected);
}
