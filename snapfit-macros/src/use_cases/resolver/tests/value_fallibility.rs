use rstest::rstest;

use super::*;

/// The value fallibility of `user`, which lists `needed`, which lists `leaf`,
/// with each lifecycle and only `leaf` fallible.
fn value_fallibility_of_user(user: Lifecycle, needed: Lifecycle, leaf: Lifecycle) -> Fallibility {
    let mut leaf_dependency = dependency("leaf", &[]);
    leaf_dependency.lifecycle = leaf;
    leaf_dependency.fallibility = Fallibility::Fallible.into();
    let mut needed_dependency = dependency("needed", &["leaf"]);
    needed_dependency.lifecycle = needed;
    let mut user_dependency = dependency("user", &["needed"]);
    user_dependency.lifecycle = user;

    let plan = plan(
        container(vec![leaf_dependency, needed_dependency, user_dependency]),
        Execution::Sync,
    );

    plan.declaration_order.last().unwrap().value_fallibility
}

#[rstest]
#[case::all_transient(
    Lifecycle::Transient,
    Lifecycle::Transient,
    Lifecycle::Transient,
    Fallibility::Fallible
)]
#[case::leaf_singleton(
    Lifecycle::Transient,
    Lifecycle::Transient,
    Lifecycle::Singleton,
    Fallibility::Infallible
)]
#[case::needed_singleton(
    Lifecycle::Transient,
    Lifecycle::Singleton,
    Lifecycle::Transient,
    Fallibility::Infallible
)]
#[case::user_singleton(
    Lifecycle::Singleton,
    Lifecycle::Transient,
    Lifecycle::Transient,
    Fallibility::Infallible
)]
#[case::only_user_transient(
    Lifecycle::Transient,
    Lifecycle::Singleton,
    Lifecycle::Singleton,
    Fallibility::Infallible
)]
fn a_value_can_fail_through_fresh_transient_values_only(
    #[case] user: Lifecycle,
    #[case] needed: Lifecycle,
    #[case] leaf: Lifecycle,
    #[case] expected: Fallibility,
) {
    assert_eq!(value_fallibility_of_user(user, needed, leaf), expected);
}

#[rstest]
fn a_fallible_field_s_own_value_can_fail_whatever_its_lifecycle(
    #[values(Lifecycle::Singleton, Lifecycle::Transient)] lifecycle: Lifecycle,
) {
    let mut own = dependency("own", &[]);
    own.lifecycle = lifecycle;
    own.fallibility = Fallibility::Fallible.into();

    let plan = plan(container(vec![own]), Execution::Sync);

    assert_eq!(
        plan.declaration_order[0].value_fallibility,
        Fallibility::Fallible
    );
}

#[test]
fn a_value_can_fail_through_a_fresh_transient_it_passes_its_context_to() {
    let with_context = |text, prerequisites: &[&str]| {
        let mut declared = dependency(text, prerequisites);
        declared.lifecycle = Lifecycle::Transient;
        declared.context = Some(context("&Request", Borrowing::Shared));
        declared
    };
    let mut leaf = with_context("leaf", &[]);
    leaf.fallibility = Fallibility::Fallible.into();
    let user = with_context("user", &["leaf"]);

    let plan = plan(container(vec![leaf, user]), Execution::Sync);

    let user = plan.declaration_order.last().unwrap();
    assert!(user.prerequisites[0].delivery.is_with_context());
    assert_eq!(user.value_fallibility, Fallibility::Fallible);
}
