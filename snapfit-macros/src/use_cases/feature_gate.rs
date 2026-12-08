//! Policy: which parts of a container declaration this build of snapfit accepts.

use crate::domain::{
    Construction, ContainerDeclaration, DependencyDeclaration, DependencyName, DomainError,
    Execution, Feature, FeatureGate, FeatureProblem,
};

#[cfg(test)]
mod tests;

impl FeatureGate {
    /// Every use of a feature this build refuses, in declaration order.
    /// Planned features, with no code generation yet, are refused by every
    /// build. Features whose API is not settled yet are accepted only by
    /// a build with the `unstable` Cargo feature.
    pub(crate) fn refusals<C, F, S, T>(
        self,
        container: &ContainerDeclaration<C, F, S, T>,
    ) -> Vec<DomainError> {
        let planned = planned_features(container).map(not_yet_implemented);
        let unstable = match self {
            Self::Stable => unstable_features(container),
            Self::Unstable => Vec::new(),
        };
        planned
            .chain(unstable.into_iter().map(requires_unstable))
            .collect()
    }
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
    let async_build = match (&dependency.construction, dependency.execution) {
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

fn unstable_features<C, F, S, T>(container: &ContainerDeclaration<C, F, S, T>) -> Vec<Feature> {
    let async_mode = (container.mode == Some(Execution::Async)).then_some(Feature::AsyncMode);
    async_mode
        .into_iter()
        .chain(container.dependencies.iter().flat_map(unstable_features_of))
        .collect()
}

/// An async transient is refused by every build, so the stable build does
/// not offer the `unstable` feature for it.
fn unstable_features_of<F, T>(dependency: &DependencyDeclaration<F, T>) -> Option<Feature> {
    (dependency.execution.is_async() && dependency.lifecycle.is_singleton())
        .then(|| async_dependency(&dependency.name))
}

fn generic_container<C, F, S, T>(container: &ContainerDeclaration<C, F, S, T>) -> Feature {
    Feature::GenericContainer {
        container: container.name.clone(),
    }
}

fn async_dependency(dependency: &DependencyName) -> Feature {
    Feature::AsyncDependency {
        dependency: dependency.clone(),
    }
}

fn not_yet_implemented(feature: Feature) -> DomainError {
    FeatureProblem::NotYetImplemented(feature).into()
}

fn requires_unstable(feature: Feature) -> DomainError {
    FeatureProblem::RequiresUnstable(feature).into()
}
