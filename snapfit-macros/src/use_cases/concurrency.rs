//! Policy: whether the container builds its async values concurrently, and
//! which singletons a concurrent build shares.

use std::rc::Rc;

use crate::domain::{
    AsyncProblem, Concurrency, ContainerDeclaration, DependencyDeclaration, DomainError,
    SettingPlace, Step,
};

#[cfg(test)]
mod tests;

/// What `concurrent_build` asks for, or its refusal, at the setting, when
/// no field is async and there is nothing to build concurrently.
pub(crate) fn container_concurrency<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Result<Concurrency, DomainError> {
    let setting = container.concurrency;
    match setting.concurrency {
        Concurrency::Concurrent if !container.dependencies.iter().any(is_async) => {
            let refusal = DomainError::from(AsyncProblem::NothingToBuildConcurrently(
                container.name.clone(),
            ));
            Err(match setting.position {
                Some(position) => refusal.at_setting(SettingPlace::Container(position)),
                None => refusal,
            })
        }
        concurrency => Ok(concurrency),
    }
}

fn is_async<F, T>(dependency: &DependencyDeclaration<F, T>) -> bool {
    dependency.execution.is_async()
}

/// The singletons another singleton reads while it is built, in
/// construction order: those a concurrent build shares.
pub(crate) fn shared_singletons<F>(construction_order: &[Rc<Step<F>>]) -> Vec<Rc<Step<F>>> {
    construction_order
        .iter()
        .filter(|step| is_read_by_a_singleton(step, construction_order))
        .cloned()
        .collect()
}

fn is_read_by_a_singleton<F>(singleton: &Rc<Step<F>>, steps: &[Rc<Step<F>>]) -> bool {
    steps
        .iter()
        .filter(is_singleton)
        .flat_map(|step| &step.read)
        .any(|read| Rc::ptr_eq(read, singleton))
}

fn is_singleton<F>(step: &&Rc<Step<F>>) -> bool {
    step.lifecycle.is_singleton()
}
