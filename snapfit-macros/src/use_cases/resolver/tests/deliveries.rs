use super::*;

fn deliveries_to(dependent: Lifecycle, prerequisite: Lifecycle) -> Vec<Delivery> {
    let mut needed = dependency("needed", &[]);
    needed.lifecycle = prerequisite;
    let mut user = dependency("user", &["needed"]);
    user.lifecycle = dependent;

    let plan = plan(container(vec![needed, user]), Execution::Sync);

    let user = plan.declaration_order.last().unwrap();
    user.prerequisites
        .iter()
        .map(|link| link.delivery)
        .collect()
}

#[test]
fn a_dependent_receives_a_value_unless_a_singleton_lists_a_transient() {
    let cases = [
        (Lifecycle::Singleton, Lifecycle::Singleton, Delivery::Value),
        (
            Lifecycle::Singleton,
            Lifecycle::Transient,
            Delivery::Provider,
        ),
        (Lifecycle::Transient, Lifecycle::Singleton, Delivery::Value),
        (Lifecycle::Transient, Lifecycle::Transient, Delivery::Value),
    ];

    for (dependent, prerequisite, delivery) in cases {
        assert_eq!(
            deliveries_to(dependent, prerequisite),
            [delivery],
            "{dependent:?} depending on {prerequisite:?}"
        );
    }
}
