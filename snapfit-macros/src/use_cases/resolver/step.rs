//! Policy: the step that builds a declared dependency, which the resolver places.

mod delivery;
mod held;
mod value_fallibility;

use std::rc::Rc;

use crate::domain::{Call, DependencyDeclaration, Dispatch, Lifecycle, Step};
use delivery::link_to;
use held::held_by;
use value_fallibility::value_fallibility;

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
    let held = match lifecycle {
        Lifecycle::Transient => held_by(&links),
        Lifecycle::Singleton => Vec::new(),
    };
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step.value_fallibility = value_fallibility(fallibility, &step.prerequisites);
    step.held = held;
    step
}
