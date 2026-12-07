//! Policy: the step that builds a declared dependency, which the resolver
//! places, and whether building one of its values can fail.

use super::delivery::links_of;
use super::error_report::error_report;
use super::walk::Resolved;
use crate::domain::{Call, Delivery, DependencyDeclaration, Dispatch, Fallibility, Link, Step};

/// The step that builds `declaration` by `call`, from the steps of its prerequisites.
pub(super) fn step_of<F, T: PartialEq>(
    declaration: DependencyDeclaration<F, T>,
    call: Call,
    dispatch: Dispatch,
    prerequisites: Vec<Resolved<F, T>>,
) -> Step<F> {
    let links = links_of(&declaration, &call, prerequisites);
    let DependencyDeclaration {
        name,
        syntax,
        lifecycle,
        execution,
        fallibility,
        context,
        error,
        ..
    } = declaration;
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step.context = context.map(|context| context.borrowing);
    step.value_fallibility = value_fallibility(fallibility, &step.prerequisites);
    if step.value_fallibility.is_fallible() {
        step.error_report = error_report(fallibility, error.as_ref(), &step.prerequisites);
    }
    step
}

/// A value can fail when its own build can, or when a fresh value of a
/// transient it receives can.
fn value_fallibility<F>(own: Fallibility, links: &[Link<F>]) -> Fallibility {
    if own.is_fallible() || links.iter().any(is_fallible_fresh_value) {
        Fallibility::Fallible
    } else {
        Fallibility::Infallible
    }
}

/// A transient passed a context is built afresh for the dependent, like one
/// it receives as a value.
pub(super) fn is_fallible_fresh_value<F>(link: &Link<F>) -> bool {
    let fresh = match link.delivery {
        Delivery::Value | Delivery::WithContext(_) => link.step.lifecycle.is_transient(),
        Delivery::Provider => false,
    };
    fresh && link.step.value_fallibility.is_fallible()
}
