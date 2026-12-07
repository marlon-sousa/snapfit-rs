//! Policy: the step that builds a declared dependency, which the resolver
//! places, and how each of its prerequisites is delivered to it.

use std::rc::Rc;

use crate::domain::{Call, Delivery, DependencyDeclaration, Dispatch, Lifecycle, Link, Step};

/// The step that builds `declaration` by `call`, from the steps of its prerequisites.
pub(super) fn step_of<F, T>(
    declaration: DependencyDeclaration<F, T>,
    call: Call,
    dispatch: Dispatch,
    prerequisites: Vec<Rc<Step<F>>>,
) -> Step<F> {
    let DependencyDeclaration {
        name,
        syntax,
        lifecycle,
        execution,
        fallibility,
        ..
    } = declaration;
    let links = prerequisites
        .into_iter()
        .map(|prerequisite| link_to(lifecycle, prerequisite))
        .collect();
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step
}

/// A singleton receives a provider of each transient it lists, so that it
/// never keeps one value built at boot; everything else receives a value.
fn link_to<F>(dependent: Lifecycle, prerequisite: Rc<Step<F>>) -> Link<F> {
    let delivery = match (dependent, prerequisite.lifecycle) {
        (Lifecycle::Singleton, Lifecycle::Transient) => Delivery::Provider,
        (Lifecycle::Singleton | Lifecycle::Transient, Lifecycle::Singleton)
        | (Lifecycle::Transient, Lifecycle::Transient) => Delivery::Value,
    };
    Link::new(prerequisite, delivery)
}
