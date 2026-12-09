//! Policy: whether the container is built at once or awaited, from its singletons.

use crate::domain::{ContainerDeclaration, DependencyDeclaration, Execution};

#[cfg(test)]
mod tests;

/// Async when any singleton is; a transient never makes the container async,
/// since a singleton receives a transient's provider, not its value.
pub(crate) fn container_execution<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Execution {
    if container.dependencies.iter().any(is_async_singleton) {
        Execution::Async
    } else {
        Execution::Sync
    }
}

fn is_async_singleton<F, T>(dependency: &DependencyDeclaration<F, T>) -> bool {
    dependency.lifecycle.is_singleton() && dependency.execution.is_async()
}
