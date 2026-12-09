//! Policy: whether the container builds its async values concurrently.

use crate::domain::{
    AsyncProblem, Concurrency, ContainerDeclaration, DependencyDeclaration, DomainError,
    SettingPlace,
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
