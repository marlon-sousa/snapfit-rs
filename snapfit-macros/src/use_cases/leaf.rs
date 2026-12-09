//! Policy: which fields the container's `leaf_build` builds.

use crate::domain::DependencyDeclaration;

/// A field with no `deps` and no `build` of its own. An async or fallible
/// leaf is built by the function `leaf_build` names, awaited or returning a
/// `Result`, as `build = constructor(<fn>)` on the field would build it.
pub(crate) fn is_leaf<F, T>(dependency: &DependencyDeclaration<F, T>) -> bool {
    dependency.construction.is_none()
        && dependency.prerequisites.is_empty()
        && dependency.parent_prerequisites.is_empty()
}

#[cfg(test)]
mod tests;
