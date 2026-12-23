use rstest::rstest;

use super::*;
use crate::domain::{Constructor, Wrapping};

fn constructor() -> Call {
    Call::Constructor {
        constructor: Constructor::New,
        wrapping: Wrapping::None,
    }
}

#[rstest]
#[case::a_factory_with_a_borrowed_context(
    Call::Factory,
    Some(Borrowing::Shared),
    TypeSpelling::Unnameable,
    Capturing::EveryBorrow
)]
#[case::a_factory_with_a_static_context(
    Call::Factory,
    Some(Borrowing::SharedStatic),
    TypeSpelling::Unnameable,
    Capturing::ByEdition
)]
#[case::a_factory_with_an_owned_context(
    Call::Factory,
    Some(Borrowing::Owned),
    TypeSpelling::Unnameable,
    Capturing::ByEdition
)]
#[case::a_factory_with_no_context(
    Call::Factory,
    None,
    TypeSpelling::Unnameable,
    Capturing::ByEdition
)]
#[case::a_factory_of_a_type_written_out(
    Call::Factory,
    Some(Borrowing::Shared),
    TypeSpelling::Written,
    Capturing::ByEdition
)]
#[case::a_constructor_which_receives_no_context(
    constructor(),
    Some(Borrowing::Shared),
    TypeSpelling::Unnameable,
    Capturing::ByEdition
)]
fn a_factory_s_impl_trait_captures_the_context_it_borrows(
    #[case] call: Call,
    #[case] context: Option<Borrowing>,
    #[case] spelling: TypeSpelling,
    #[case] expected: Capturing,
) {
    assert_eq!(capturing(&call, context, spelling), expected);
}
