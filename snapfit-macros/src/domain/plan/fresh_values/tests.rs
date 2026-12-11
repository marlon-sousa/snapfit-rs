use std::rc::Rc;

use rstest::rstest;

use super::*;
use crate::domain::{
    Binding, Call, Constructor, Delivery, DependencyName, Execution, Lifecycle, Link, Wrapping,
};

fn transient() -> Step<()> {
    transient_receiving(Vec::new())
}

fn transient_receiving(prerequisites: Vec<Link<()>>) -> Step<()> {
    let call = Call::Constructor {
        constructor: Constructor::New,
        wrapping: Wrapping::None,
    };
    Step::new(
        DependencyName::new("request").unwrap(),
        (),
        Lifecycle::Transient,
        Execution::Sync,
        Fallibility::Infallible,
        call,
        prerequisites,
    )
}

#[rstest]
#[case::sequential_build(
    Concurrency::Sequential,
    Gathering::Joined,
    Fallibility::Fallible,
    FreshValues::OneAfterAnother
)]
#[case::nothing_to_join(
    Concurrency::Concurrent,
    Gathering::InPlace,
    Fallibility::Fallible,
    FreshValues::OneAfterAnother
)]
#[case::joined_and_infallible(
    Concurrency::Concurrent,
    Gathering::Joined,
    Fallibility::Infallible,
    FreshValues::Joined
)]
#[case::joined_and_fallible(
    Concurrency::Concurrent,
    Gathering::Joined,
    Fallibility::Fallible,
    FreshValues::Drained
)]
fn a_value_joins_its_fresh_values_only_when_built_concurrently_and_drains_them_when_it_can_fail(
    #[case] concurrency: Concurrency,
    #[case] gathering: Gathering,
    #[case] fallibility: Fallibility,
    #[case] expected: FreshValues,
) {
    let mut step = transient();
    step.value_gathering = gathering;
    step.value_fallibility = fallibility;

    assert_eq!(step.fresh_values(concurrency), expected);
}

/// A step that receives one fresh value, joined or built in place.
fn receiving(gathering: Gathering) -> Step<()> {
    let mut link = Link::new(Rc::new(transient()), Delivery::Value);
    link.gathering = gathering;
    transient_receiving(vec![link])
}

#[rstest]
#[case::one_after_another(FreshValues::OneAfterAnother, Gathering::Joined, false)]
#[case::joined_with_a_joined_link(FreshValues::Joined, Gathering::Joined, true)]
#[case::joined_with_none_joined_here(FreshValues::Joined, Gathering::InPlace, false)]
#[case::drained_with_none_joined_here(FreshValues::Drained, Gathering::InPlace, true)]
fn a_step_gathers_what_it_receives_when_it_joins_or_drains(
    #[case] fresh: FreshValues,
    #[case] gathering: Gathering,
    #[case] expected: bool,
) {
    assert_eq!(receiving(gathering).gathers(fresh), expected);
}

#[rstest]
#[case::one_after_another_a_joined_link(FreshValues::OneAfterAnother, Gathering::Joined, false)]
#[case::joined_a_joined_link(FreshValues::Joined, Gathering::Joined, true)]
#[case::drained_a_joined_link(FreshValues::Drained, Gathering::Joined, true)]
#[case::one_after_another_one_in_place(FreshValues::OneAfterAnother, Gathering::InPlace, false)]
#[case::joined_one_in_place(FreshValues::Joined, Gathering::InPlace, false)]
#[case::drained_one_in_place(FreshValues::Drained, Gathering::InPlace, false)]
fn a_fresh_value_is_joined_only_when_built_concurrently_and_gathered_to_be_joined(
    #[case] fresh: FreshValues,
    #[case] gathering: Gathering,
    #[case] expected: bool,
) {
    assert_eq!(fresh.joins(gathering), expected);
}

#[rstest]
#[case::a_singleton_one_after_another(Binding::Nothing, FreshValues::OneAfterAnother, false)]
#[case::a_singleton_drained(Binding::Nothing, FreshValues::Drained, true)]
#[case::a_factory_transient(Binding::Received, FreshValues::OneAfterAnother, true)]
#[case::a_transient_received_and_awaited(
    Binding::ReceivedAndAwaited,
    FreshValues::OneAfterAnother,
    true
)]
#[case::any_other_transient(Binding::Everything, FreshValues::OneAfterAnother, true)]
fn a_step_binds_what_it_receives_when_it_gathers_it_or_its_binding_says_so(
    #[case] binding: Binding,
    #[case] fresh: FreshValues,
    #[case] expected: bool,
) {
    let mut step = receiving(Gathering::InPlace);
    step.binding = binding;

    assert_eq!(step.binds_received(fresh), expected);
}

#[test]
fn a_transient_that_receives_nothing_binds_nothing_it_receives() {
    let mut step = transient();
    step.binding = Binding::Everything;

    assert!(!step.binds_received(FreshValues::OneAfterAnother));
}
