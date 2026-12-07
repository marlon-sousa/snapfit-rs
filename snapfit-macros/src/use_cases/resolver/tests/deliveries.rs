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

fn transient(text: &str, prerequisites: &[&str]) -> DependencyDeclaration<&'static str> {
    let mut dependency = dependency(text, prerequisites);
    dependency.lifecycle = Lifecycle::Transient;
    dependency
}

fn step_named<'a>(
    plan: &'a ConstructionPlan<(), &'static str>,
    text: &str,
) -> &'a Step<&'static str> {
    plan.declaration_order
        .iter()
        .find(|step| step.name.as_str() == text)
        .unwrap()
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

#[test]
fn a_provider_holds_each_singleton_of_its_chain_once_in_the_order_first_met() {
    let plan = plan(
        container(vec![
            dependency("config", &[]),
            dependency("db", &[]),
            transient("prices", &["db", "config"]),
            transient("quote", &["config", "prices", "db"]),
        ]),
        Execution::Sync,
    );

    let quote = step_named(&plan, "quote");
    assert_eq!(step_names(&quote.held), ["config", "db"]);
    assert!(Rc::ptr_eq(&quote.held[0], &plan.construction_order[0]));
}

#[test]
fn a_singleton_taking_a_provider_is_built_after_the_singletons_the_provider_holds() {
    let plan = plan(
        container(vec![
            dependency("checkout", &["cart"]),
            transient("cart", &["prices"]),
            transient("prices", &["config"]),
            dependency("config", &[]),
        ]),
        Execution::Sync,
    );

    let singletons: Vec<_> = plan.singletons().map(|step| step.name.as_str()).collect();
    assert_eq!(singletons, ["config", "checkout"]);
}

#[test]
fn a_provider_leading_back_to_its_singleton_is_a_cycle() {
    let errors = errors_of(vec![
        dependency("checkout", &["cart"]),
        transient("cart", &["checkout"]),
    ]);

    assert_eq!(
        errors,
        [DomainError::Graph(GraphProblem::Cycle {
            start: name("checkout"),
            through: names(&["cart"]),
        })]
    );
}
