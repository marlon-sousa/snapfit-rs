//! Policy: the step that builds a declared dependency, which the resolver places.

mod binding;
mod capturing;
mod check;
mod fresh_value;
mod gathering;
mod held;
mod value_execution;
mod value_fallibility;

use super::delivery::links_of;
use super::error_report::error_report;
use super::walk::Resolved;
use crate::domain::{Call, DependencyDeclaration, Dispatch, Lifecycle, Step};
use binding::binding;
use capturing::capturing;
use check::{async_check, sync_check};
use gathering::{gathered, value_gathering};
use held::held_by;
use value_execution::value_execution;
pub(super) use value_fallibility::is_fallible_fresh_value;
use value_fallibility::value_fallibility;

/// The step that builds `declaration` by `call`, from the steps of its prerequisites.
pub(super) fn step_of<F, T>(
    declaration: DependencyDeclaration<F, T>,
    call: Call,
    dispatch: Dispatch,
    prerequisites: Vec<Resolved<F>>,
) -> Step<F> {
    let links = gathered(links_of(&declaration, prerequisites));
    let read = held_by(&links);
    let held = match declaration.lifecycle {
        Lifecycle::Transient => read.clone(),
        Lifecycle::Singleton => Vec::new(),
    };
    let DependencyDeclaration {
        name,
        syntax,
        lifecycle,
        execution,
        fallibility,
        context,
        error,
        spelling,
        implementation,
        ..
    } = declaration;
    let fallibility = fallibility.value();
    let execution = execution.value();
    let binding = binding(lifecycle, &call, spelling);
    let built = implementation.built_spelling(spelling);
    let sync_check = sync_check(&call, binding, built);
    let async_check = async_check(&call, binding, built);
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.binding = binding;
    step.sync_check = sync_check;
    step.async_check = async_check;
    step.dispatch = dispatch;
    step.context = context.map(|context| context.borrowing);
    step.capturing = capturing(&step.call, step.context, spelling);
    step.value_execution = value_execution(execution, &step.prerequisites);
    step.value_fallibility = value_fallibility(fallibility, &step.prerequisites);
    step.value_gathering = value_gathering(&step.prerequisites);
    if step.value_fallibility.is_fallible() {
        step.error_report = error_report(fallibility, error.as_ref(), &step.prerequisites);
    }
    step.held = held;
    step.read = read;
    step
}
