//! Policy: the field defaults, which give each field the `async` and
//! `fallible` it does not write, from the container's `field_defaults`, and
//! refuse each field that `Default::default()` would build though it is async
//! or fallible, by its own setting or by a default.

use crate::domain::{
    BuildProblem, Construction, Constructor, ContainerDeclaration, DefaultBuild,
    DependencyDeclaration, DomainError, Execution, Fallibility, FieldDefaults, FieldSetting,
    SettingSource,
};
use crate::use_cases::leaf::is_leaf;

#[cfg(test)]
mod tests;

/// The declaration, with its syntax borrowed, in which every field that does
/// not write `async` or `fallible` takes the container's default, if it has
/// one. A field's own setting wins.
pub(crate) fn follow_field_defaults<C, F, S: Clone, T: Clone>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> ContainerDeclaration<&C, &F, S, T> {
    let mut followed = container.borrowed();
    for dependency in &mut followed.dependencies {
        follow(dependency, &container.field_defaults);
    }
    followed
}

fn follow<F, T>(dependency: &mut DependencyDeclaration<F, T>, defaults: &FieldDefaults) {
    dependency.execution = dependency.execution.or_default_of(defaults.execution);
    dependency.fallibility = dependency.fallibility.or_default_of(defaults.fallibility);
}

/// Every field that `Default::default()` would build, by its own `build =
/// default` or by the container's `leaf_build = default`, though its own
/// setting or a default of `field_defaults` makes it async or fallible.
pub(crate) fn default_violations<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Vec<DomainError> {
    let leaf = &container.field_defaults.leaf;
    container
        .dependencies
        .iter()
        .flat_map(|dependency| unfollowable(dependency, leaf))
        .collect()
}

fn unfollowable<F, T>(
    dependency: &DependencyDeclaration<F, T>,
    leaf: &Constructor,
) -> Vec<DomainError> {
    let Some(build) = default_build(dependency, leaf) else {
        return Vec::new();
    };
    let awaited = source(dependency.execution, Execution::Async)
        .map(|from| cannot_await(dependency, from, build));
    let fallible = source(dependency.fallibility, Fallibility::Fallible)
        .map(|from| cannot_fail(dependency, from, build));
    awaited.into_iter().chain(fallible).collect()
}

/// What would build the field by `Default::default()`, if anything does.
fn default_build<F, T>(
    dependency: &DependencyDeclaration<F, T>,
    leaf: &Constructor,
) -> Option<DefaultBuild> {
    let own_default = Construction::Constructor(Constructor::Default);
    match &dependency.construction {
        Some(construction) if *construction == own_default => Some(DefaultBuild::Own),
        None if is_leaf(dependency) && *leaf == Constructor::Default => Some(DefaultBuild::Leaf),
        _ => None,
    }
}

/// Who makes the setting `needed`, when it is.
fn source<V: PartialEq>(setting: FieldSetting<V>, needed: V) -> Option<SettingSource> {
    match setting {
        FieldSetting::Written(value) if value == needed => Some(SettingSource::Field),
        FieldSetting::Defaulted(value) if value == needed => Some(SettingSource::FieldDefaults),
        _ => None,
    }
}

fn cannot_await<F, T>(
    dependency: &DependencyDeclaration<F, T>,
    from: SettingSource,
    build: DefaultBuild,
) -> DomainError {
    BuildProblem::DefaultCannotAwait {
        dependency: dependency.name.clone(),
        from,
        build,
    }
    .into()
}

fn cannot_fail<F, T>(
    dependency: &DependencyDeclaration<F, T>,
    from: SettingSource,
    build: DefaultBuild,
) -> DomainError {
    BuildProblem::DefaultCannotFail {
        dependency: dependency.name.clone(),
        from,
        build,
    }
    .into()
}
