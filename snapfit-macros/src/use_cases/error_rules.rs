//! Policy: what a transient's `error` needs beside it, once it reads.

use crate::domain::{
    ContainerDeclaration, DependencyDeclaration, DomainError, FieldSetting, TypedErrorProblem,
};

#[cfg(test)]
mod tests;

/// An `error` on a transient that cannot fail, by its own setting or by the
/// container's `field_defaults`, which would name the error of a build that
/// returns none. An `error` on a singleton is planned, and
/// refused by the feature gate instead.
pub(crate) fn error_violations<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Vec<DomainError> {
    container
        .dependencies
        .iter()
        .filter(names_an_error_it_cannot_return)
        .map(without_fallible)
        .collect()
}

fn names_an_error_it_cannot_return<F, T>(dependency: &&DependencyDeclaration<F, T>) -> bool {
    dependency.error.is_some() && dependency.lifecycle.is_transient() && !dependency.is_fallible()
}

/// The refusal, in words that say who made the field infallible: the field
/// itself, the container's `field_defaults`, or no one.
fn without_fallible<F, T>(dependency: &DependencyDeclaration<F, T>) -> DomainError {
    let dependency_name = dependency.name.clone();
    match dependency.fallibility {
        FieldSetting::Written(_) => TypedErrorProblem::SaysInfallible {
            dependency: dependency_name,
        },
        FieldSetting::Defaulted(_) => TypedErrorProblem::InfallibleByDefault {
            dependency: dependency_name,
        },
        FieldSetting::Unwritten => TypedErrorProblem::WithoutFallible {
            dependency: dependency_name,
        },
    }
    .into()
}
