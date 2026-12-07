//! Policy: the step that builds a declared dependency, which the resolver
//! places, how each of its prerequisites is delivered to it, and the
//! singletons its provider holds.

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
    let links: Vec<_> = prerequisites
        .into_iter()
        .map(|prerequisite| link_to(lifecycle, prerequisite))
        .collect();
    let held = held_by(&links);
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step.held = held;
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

/// Each singleton linked, and each one a linked transient holds, in the
/// order they are first met, once.
fn held_by<F>(links: &[Link<F>]) -> Vec<Rc<Step<F>>> {
    links
        .iter()
        .flat_map(singletons_behind)
        .fold(Vec::new(), add_once)
}

fn singletons_behind<F>(link: &Link<F>) -> Vec<Rc<Step<F>>> {
    match link.step.lifecycle {
        Lifecycle::Singleton => vec![Rc::clone(&link.step)],
        Lifecycle::Transient => link.step.held.clone(),
    }
}

fn add_once<F>(mut held: Vec<Rc<Step<F>>>, step: Rc<Step<F>>) -> Vec<Rc<Step<F>>> {
    if !held.iter().any(|kept| Rc::ptr_eq(kept, &step)) {
        held.push(step);
    }
    held
}
