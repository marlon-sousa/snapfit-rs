//! Policy: whether a field's getter is `get_<field>` or `try_get_<field>`,
//! read from the declarations before they are resolved. Plays the role of
//! its parent.

use std::collections::{HashMap, HashSet};

use crate::domain::{DependencyDeclaration, DependencyName};

/// The container's fields by name, to follow a transient's value chain.
pub(super) struct GetterForms<'a, F, T> {
    by_name: HashMap<&'a DependencyName, &'a DependencyDeclaration<F, T>>,
}

impl<'a, F, T> GetterForms<'a, F, T> {
    pub(super) fn new(dependencies: &'a [DependencyDeclaration<F, T>]) -> Self {
        Self {
            by_name: dependencies.iter().map(by_name).collect(),
        }
    }

    /// A singleton's getter is always `get_<field>`; a transient's is
    /// `try_get_<field>` when it can fail itself, or through a fresh value
    /// of a transient it lists.
    pub(super) fn has_get_getter(&self, dependency: &DependencyDeclaration<F, T>) -> bool {
        dependency.lifecycle.is_singleton() || !self.can_fail(dependency, &mut HashSet::new())
    }

    /// A field met twice on the chain is a cycle, reported by the resolver,
    /// and adds nothing here.
    fn can_fail(
        &self,
        dependency: &'a DependencyDeclaration<F, T>,
        visited: &mut HashSet<&'a DependencyName>,
    ) -> bool {
        if dependency.lifecycle.is_singleton() || !visited.insert(&dependency.name) {
            return false;
        }
        dependency.fallibility.is_fallible()
            || dependency
                .prerequisites
                .iter()
                .filter_map(|prerequisite| self.by_name.get(&prerequisite.field))
                .any(|needed| self.can_fail(needed, visited))
    }
}

fn by_name<F, T>(
    dependency: &DependencyDeclaration<F, T>,
) -> (&DependencyName, &DependencyDeclaration<F, T>) {
    (&dependency.name, dependency)
}
