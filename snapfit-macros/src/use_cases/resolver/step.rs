//! Policy: the step that builds a declared dependency, which the resolver places.

mod held;
mod value_fallibility;

use super::delivery::links_of;
use super::walk::Resolved;
use crate::domain::{Call, DependencyDeclaration, Dispatch, Lifecycle, Step};
use held::held_by;
use value_fallibility::value_fallibility;

/// The step that builds `declaration` by `call`, from the steps of its prerequisites.
pub(super) fn step_of<F, T: PartialEq>(
    declaration: DependencyDeclaration<F, T>,
    call: Call,
    dispatch: Dispatch,
    prerequisites: Vec<Resolved<F, T>>,
) -> Step<F> {
    let links = links_of(&declaration, &call, prerequisites);
    let held = match declaration.lifecycle {
        Lifecycle::Transient => held_by(&links),
        Lifecycle::Singleton => Vec::new(),
    };
    let DependencyDeclaration {
        name,
        syntax,
        lifecycle,
        execution,
        fallibility,
        context,
        ..
    } = declaration;
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step.context = context.map(|context| context.borrowing);
    step.value_fallibility = value_fallibility(fallibility, &step.prerequisites);
    step.held = held;
    step
}
