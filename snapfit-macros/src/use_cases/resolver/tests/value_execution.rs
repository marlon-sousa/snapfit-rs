use rstest::rstest;

use super::*;

/// The value execution of `user`, which lists `needed`, which lists `leaf`,
/// with each lifecycle and only `leaf` async.
fn value_execution_of_user(user: Lifecycle, needed: Lifecycle, leaf: Lifecycle) -> Execution {
    let mut leaf_dependency = dependency("leaf", &[]);
    leaf_dependency.lifecycle = leaf;
    leaf_dependency.execution = Execution::Async.into();
    let mut needed_dependency = dependency("needed", &["leaf"]);
    needed_dependency.lifecycle = needed;
    let mut user_dependency = dependency("user", &["needed"]);
    user_dependency.lifecycle = user;

    let plan = plan(
        container(vec![leaf_dependency, needed_dependency, user_dependency]),
        Execution::Async,
    );

    plan.declaration_order.last().unwrap().value_execution
}

#[rstest]
#[case::through_two_transients(
    Lifecycle::Transient,
    Lifecycle::Transient,
    Lifecycle::Transient,
    Execution::Async
)]
#[case::not_through_a_singleton_leaf(
    Lifecycle::Transient,
    Lifecycle::Transient,
    Lifecycle::Singleton,
    Execution::Sync
)]
#[case::not_through_a_singleton_s_provider(
    Lifecycle::Transient,
    Lifecycle::Singleton,
    Lifecycle::Transient,
    Execution::Sync
)]
#[case::not_for_a_singleton_given_providers(
    Lifecycle::Singleton,
    Lifecycle::Transient,
    Lifecycle::Transient,
    Execution::Sync
)]
#[case::not_through_singletons(
    Lifecycle::Transient,
    Lifecycle::Singleton,
    Lifecycle::Singleton,
    Execution::Sync
)]
fn a_value_is_awaited_through_fresh_transient_values_only(
    #[case] user: Lifecycle,
    #[case] needed: Lifecycle,
    #[case] leaf: Lifecycle,
    #[case] expected: Execution,
) {
    assert_eq!(value_execution_of_user(user, needed, leaf), expected);
}

#[rstest]
#[case::singleton(Lifecycle::Singleton)]
#[case::transient(Lifecycle::Transient)]
fn an_async_field_s_own_value_is_awaited_whatever_its_lifecycle(#[case] lifecycle: Lifecycle) {
    let mut own = dependency("own", &[]);
    own.lifecycle = lifecycle;
    own.execution = Execution::Async.into();

    let plan = plan(container(vec![own]), Execution::Async);

    assert_eq!(plan.declaration_order[0].value_execution, Execution::Async);
}

#[test]
fn a_value_is_awaited_through_a_fresh_transient_it_passes_its_context_to() {
    let with_context = |text, prerequisites: &[&str]| {
        let mut declared = dependency(text, prerequisites);
        declared.lifecycle = Lifecycle::Transient;
        declared.context = Some(context((), Borrowing::Shared));
        declared
    };
    let mut leaf = with_context("leaf", &[]);
    leaf.execution = Execution::Async.into();
    let user = with_context("user", &["leaf"]);

    let plan = plan(container(vec![leaf, user]), Execution::Sync);

    let user = plan.declaration_order.last().unwrap();
    assert!(user.prerequisites[0].delivery.is_with_context());
    assert_eq!(user.value_execution, Execution::Async);
}
