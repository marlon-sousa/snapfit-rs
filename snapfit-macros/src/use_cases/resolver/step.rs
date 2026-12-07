//! Policy: the step that builds a declared dependency, which the resolver places.

use super::delivery::links_of;
use super::walk::Resolved;
use crate::domain::{Call, DependencyDeclaration, Dispatch, Step};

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
        ..
    } = declaration;
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step.context = context.map(|context| context.borrowing);
    step
}
