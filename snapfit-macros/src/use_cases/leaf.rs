//! Policy: which fields the container's `leaf_build` builds.

use crate::domain::DependencyDeclaration;

/// A field with no `deps` and no `build` of its own.
pub(crate) fn is_leaf<F, T>(dependency: &DependencyDeclaration<F, T>) -> bool {
    dependency.construction.is_none()
        && dependency.prerequisites.is_empty()
        && dependency.parent_prerequisites.is_empty()
}

#[cfg(test)]
mod tests;
