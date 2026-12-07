//! Policy: the step that builds a declared dependency, which the resolver
//! places, how each of its prerequisites is delivered to it, and whether
//! building one of its values can fail.

use std::rc::Rc;

use crate::domain::{
    Call, Delivery, DependencyDeclaration, Dispatch, Fallibility, Lifecycle, Link, Step,
};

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
    step.value_fallibility = value_fallibility(fallibility, &step.prerequisites);
    step
}

/// A value can fail when its own build can, or when a fresh value of a
/// transient it receives can; a singleton it receives is already built, and
/// a provider fails only where it is called.
fn value_fallibility<F>(own: Fallibility, links: &[Link<F>]) -> Fallibility {
    if own.is_fallible() || links.iter().any(is_fallible_fresh_value) {
        Fallibility::Fallible
    } else {
        Fallibility::Infallible
    }
}

fn is_fallible_fresh_value<F>(link: &Link<F>) -> bool {
    let fresh = match link.delivery {
        Delivery::Value => link.step.lifecycle.is_transient(),
        Delivery::Provider => false,
    };
    fresh && link.step.value_fallibility.is_fallible()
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
