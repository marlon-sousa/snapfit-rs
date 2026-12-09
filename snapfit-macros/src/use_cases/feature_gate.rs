//! Policy: which planned features a container declaration uses, which every build of snapfit refuses.

use crate::domain::{
    Construction, ContainerDeclaration, DependencyDeclaration, DependencyName, DomainError,
    Execution, Feature, FeatureProblem,
};

#[cfg(test)]
mod tests;

/// Every use of a planned feature, with no code generation yet, in
/// declaration order.
pub(crate) fn planned_refusals<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Vec<DomainError> {
    planned_features(container)
        .map(not_yet_implemented)
        .collect()
}

fn planned_features<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> impl Iterator<Item = Feature> + '_ {
    let generic = container
        .type_parameters
        .is_declared()
        .then(|| generic_container(container));
    let parent = container
        .parent
        .is_some()
        .then_some(Feature::ParentContainer);
    let introspection = container
        .introspection
        .is_on()
        .then_some(Feature::Introspection);
    generic
        .into_iter()
        .chain(parent)
        .chain(introspection)
        .chain(container.dependencies.iter().flat_map(planned_features_of))
}

fn planned_features_of<F, T>(dependency: &DependencyDeclaration<F, T>) -> Vec<Feature> {
    let name = dependency.name.clone();
    let async_build = match (&dependency.construction, dependency.execution.value()) {
        (Some(Construction::Factory), Execution::Async) => {
            Some(Feature::AsyncFactory { dependency: name })
        }
        (Some(Construction::Builder(_)), Execution::Async) => {
            Some(Feature::AsyncBuilder { dependency: name })
        }
        _ => None,
    };
    let singleton_error =
        (dependency.lifecycle.is_singleton() && dependency.error.is_some()).then(|| {
            Feature::SingletonError {
                dependency: dependency.name.clone(),
            }
        });
    let parents = dependency
        .parent_prerequisites
        .iter()
        .map(|parent| parent_dependency(parent, dependency));
    async_build
        .into_iter()
        .chain(singleton_error)
        .chain(parents)
        .collect()
}

fn parent_dependency<F, T>(
    parent: &DependencyName,
    dependency: &DependencyDeclaration<F, T>,
) -> Feature {
    Feature::ParentDependency {
        parent: parent.clone(),
        dependency: dependency.name.clone(),
    }
}

fn generic_container<C, F, S, T>(container: &ContainerDeclaration<C, F, S, T>) -> Feature {
    Feature::GenericContainer {
        container: container.name.clone(),
    }
}

fn not_yet_implemented(feature: Feature) -> DomainError {
    FeatureProblem::NotYetImplemented(feature).into()
}
