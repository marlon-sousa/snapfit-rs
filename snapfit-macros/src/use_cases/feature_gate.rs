//! Policy: which planned features a container declaration uses, which every build of snapfit refuses.

use crate::domain::{
    ContainerDeclaration, DependencyDeclaration, DependencyName, DomainError, Feature,
    FeatureProblem, SettingPosition,
};

#[cfg(test)]
mod tests;

/// Every use of a planned feature, with no code generation yet: the
/// container's first, each of its settings refused where it is written, then
/// each field's in declaration order.
pub(crate) fn planned_refusals<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Vec<DomainError> {
    let of_the_fields = container
        .dependencies
        .iter()
        .flat_map(planned_features_of)
        .map(not_yet_implemented);
    refusals_of_the_container(container)
        .chain(of_the_fields)
        .collect()
}

fn refusals_of_the_container<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> impl Iterator<Item = DomainError> {
    let positions = container.planned_positions;
    let generic = container
        .type_parameters
        .is_declared()
        .then(|| not_yet_implemented(generic_container(container)));
    let parent = container
        .parent
        .is_some()
        .then(|| planned_setting(Feature::ParentContainer, positions.parent));
    let introspection = container
        .introspection
        .is_on()
        .then(|| planned_setting(Feature::Introspection, positions.introspection));
    generic.into_iter().chain(parent).chain(introspection)
}

fn planned_setting(feature: Feature, position: Option<SettingPosition>) -> DomainError {
    not_yet_implemented(feature).at_container_setting(position)
}

fn planned_features_of<F, T>(dependency: &DependencyDeclaration<F, T>) -> Vec<Feature> {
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
    singleton_error.into_iter().chain(parents).collect()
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
