use rstest::rstest;

use super::*;

/// A transient named `text` that lists `prerequisites`, with `execution`.
fn transient(
    text: &'static str,
    prerequisites: &[&str],
    execution: Execution,
) -> DependencyDeclaration<&'static str> {
    let mut declared = dependency(text, prerequisites);
    declared.lifecycle = Lifecycle::Transient;
    declared.execution = execution.into();
    declared
}

/// The gathering of each link of the last step of the plan of `dependencies`.
fn gatherings_of_last(dependencies: Vec<DependencyDeclaration<&'static str>>) -> Vec<Gathering> {
    let plan = plan(container(dependencies), Execution::Async);
    let last = plan.declaration_order.last().unwrap();
    last.prerequisites
        .iter()
        .map(|link| link.gathering)
        .collect()
}

#[rstest]
#[case::two_async_fresh_values(Execution::Async, Execution::Async, vec![Gathering::Joined, Gathering::Joined])]
#[case::sync_beside_async(Execution::Sync, Execution::Async, vec![Gathering::InPlace, Gathering::InPlace])]
#[case::two_sync_fresh_values(Execution::Sync, Execution::Sync, vec![Gathering::InPlace, Gathering::InPlace])]
fn a_step_joins_its_async_fresh_values_only_when_two_or_more_overlap(
    #[case] first: Execution,
    #[case] second: Execution,
    #[case] expected: Vec<Gathering>,
) {
    let gatherings = gatherings_of_last(vec![
        transient("quote", &[], first),
        transient("stock", &[], second),
        transient("offer", &["quote", "stock"], Execution::Sync),
    ]);

    assert_eq!(gatherings, expected);
}

#[test]
fn a_step_does_not_join_the_providers_it_receives() {
    let gatherings = gatherings_of_last(vec![
        transient("quote", &[], Execution::Async),
        transient("stock", &[], Execution::Async),
        {
            let mut offer = dependency("offer", &["quote", "stock"]);
            offer.lifecycle = Lifecycle::Singleton;
            offer
        },
    ]);

    assert_eq!(gatherings, [Gathering::InPlace, Gathering::InPlace]);
}

#[rstest]
#[case::through_a_fresh_value(Lifecycle::Transient, Gathering::Joined)]
#[case::not_through_a_provider(Lifecycle::Singleton, Gathering::InPlace)]
fn a_value_joins_when_a_fresh_value_it_receives_joins(
    #[case] middle: Lifecycle,
    #[case] expected: Gathering,
) {
    let mut offer = transient("offer", &["quote", "stock"], Execution::Sync);
    offer.lifecycle = middle;
    let plan = plan(
        container(vec![
            transient("quote", &[], Execution::Async),
            transient("stock", &[], Execution::Async),
            offer,
            transient("booking", &["offer"], Execution::Sync),
        ]),
        Execution::Async,
    );

    let booking = plan.declaration_order.last().unwrap();
    assert_eq!(booking.value_gathering, expected);
}
