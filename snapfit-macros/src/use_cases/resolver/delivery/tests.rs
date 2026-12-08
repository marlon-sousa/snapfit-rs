use super::super::resolve;
use crate::domain::{
    Borrowing, Construction, ContainerDeclaration, ContainerName, ContextPassing, Delivery,
    DependencyDeclaration, Execution, Fallibility, Lifecycle,
};
use crate::test_support::{context, name, prerequisites};

type Field = DependencyDeclaration<&'static str, &'static str>;

/// A transient named `text` needing `prerequisites`, whose context is
/// compared as `context`, if any.
fn transient(text: &str, needs: &[&str], compared: Option<(&'static str, Borrowing)>) -> Field {
    let mut field = DependencyDeclaration::new(name(text), "syntax");
    field.prerequisites = prerequisites(needs);
    field.lifecycle = Lifecycle::Transient;
    field.context = compared.map(declared_context);
    field
}

fn declared_context(
    (compared, borrowing): (&'static str, Borrowing),
) -> crate::domain::Context<&'static str> {
    context(compared, borrowing)
}

/// The delivery of each prerequisite of the last field.
fn deliveries(fields: Vec<Field>) -> Vec<Delivery> {
    let mut container =
        ContainerDeclaration::<(), _, (), _>::new(ContainerName::new("App").unwrap(), ());
    container.dependencies = fields;
    let plan = resolve(&container).unwrap().into_plan::<(), &'static str>(
        Execution::Sync,
        Fallibility::Infallible,
        Vec::new(),
    );
    let user = plan.declaration_order.last().unwrap();
    user.prerequisites
        .iter()
        .map(|link| link.delivery)
        .collect()
}

const REQUEST: Option<(&str, Borrowing)> = Some(("&Request", Borrowing::Shared));

#[test]
fn a_transient_builds_a_dependency_with_its_own_context_when_the_types_are_the_same() {
    let found = deliveries(vec![
        transient("filter", &[], REQUEST),
        transient("report", &["filter"], REQUEST),
    ]);
    assert_eq!(found, [Delivery::WithContext(ContextPassing::Shared)]);
}

#[test]
fn a_dependent_that_cannot_supply_the_context_receives_the_provider() {
    let mut factory = transient("report", &["filter"], REQUEST);
    factory.construction = Some(Construction::Factory);
    let mut singleton = transient("report", &["filter"], None);
    singleton.lifecycle = Lifecycle::Singleton;
    let cases = [
        (
            "a transient with no context",
            transient("report", &["filter"], None),
        ),
        (
            "a transient with another context",
            transient("report", &["filter"], Some(("&Other", Borrowing::Shared))),
        ),
        (
            "a transient owning the type the dependency borrows",
            transient("report", &["filter"], Some(("Request", Borrowing::Owned))),
        ),
        ("a factory transient with the same context", factory),
        ("a singleton", singleton),
    ];
    for (case, report) in cases {
        let found = deliveries(vec![transient("filter", &[], REQUEST), report]);
        assert_eq!(found, [Delivery::Provider], "{case}");
    }
}

#[test]
fn a_transient_without_a_context_is_a_fresh_value_for_a_transient_with_one() {
    let found = deliveries(vec![
        transient("filter", &[], None),
        transient("report", &["filter"], REQUEST),
    ]);
    assert_eq!(found, [Delivery::Value]);
}

#[test]
fn an_owned_context_is_cloned_for_each_dependency_but_the_last_which_takes_it() {
    let owned = Some(("Request", Borrowing::Owned));
    let found = deliveries(vec![
        transient("config", &[], None),
        transient("filter", &[], owned),
        transient("audit", &[], owned),
        transient("report", &["filter", "config", "audit", "filter"], owned),
    ]);
    assert_eq!(
        found,
        [
            Delivery::WithContext(ContextPassing::Cloned),
            Delivery::Value,
            Delivery::WithContext(ContextPassing::Cloned),
            Delivery::WithContext(ContextPassing::Moved),
        ]
    );
}

#[test]
fn a_static_context_is_shared_like_any_borrowed_one() {
    let forever = Some(("&'static Request", Borrowing::SharedStatic));
    let found = deliveries(vec![
        transient("filter", &[], forever),
        transient("audit", &[], forever),
        transient("report", &["filter", "audit"], forever),
    ]);
    assert_eq!(found, [Delivery::WithContext(ContextPassing::Shared); 2]);
}
