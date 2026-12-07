//! Policy: whether a field's getter is `get_<field>` or `try_get_<field>`,
//! read from the declarations before they are resolved. Plays the role of
//! its parent.

use std::collections::{HashMap, HashSet};

use crate::domain::{DependencyDeclaration, DependencyName};
use crate::use_cases::resolver::receives_provider;

/// The container's fields by name, to follow a transient's value chain.
pub(super) struct GetterForms<'a, F, T> {
    by_name: HashMap<&'a DependencyName, &'a DependencyDeclaration<F, T>>,
}

impl<'a, F, T: PartialEq> GetterForms<'a, F, T> {
    pub(super) fn new(dependencies: &'a [DependencyDeclaration<F, T>]) -> Self {
        Self {
            by_name: dependencies.iter().map(by_name).collect(),
        }
    }

    /// A singleton's getter is always `get_<field>`; a transient's is
    /// `try_get_<field>` when it can fail itself, or through a fresh value
    /// of a transient it lists; a transient it receives as a provider adds
    /// nothing, as the resolver's delivery decides.
    pub(super) fn has_get_getter(&self, dependency: &DependencyDeclaration<F, T>) -> bool {
        dependency.lifecycle.is_singleton() || !self.can_fail(dependency, &mut HashSet::new())
    }

    /// A field met again was already followed, or closes a cycle the
    /// resolver reports; either way it adds nothing.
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
                .any(|prerequisite| self.can_fail_through(dependency, &prerequisite.field, visited))
    }

    /// A name no field has is reported by the resolver; the chain behind it
    /// is unknown, so it counts as failing and no clash is reported for it.
    fn can_fail_through(
        &self,
        dependent: &DependencyDeclaration<F, T>,
        name: &DependencyName,
        visited: &mut HashSet<&'a DependencyName>,
    ) -> bool {
        self.by_name
            .get(name)
            .is_none_or(|needed| self.fails_as_value(dependent, needed, visited))
    }

    /// A field received as a provider adds nothing to its dependent's
    /// chain, whose getter it never makes fail.
    fn fails_as_value(
        &self,
        dependent: &DependencyDeclaration<F, T>,
        needed: &'a DependencyDeclaration<F, T>,
        visited: &mut HashSet<&'a DependencyName>,
    ) -> bool {
        !receives_provider(dependent, needed) && self.can_fail(needed, visited)
    }
}

fn by_name<F, T>(
    dependency: &DependencyDeclaration<F, T>,
) -> (&DependencyName, &DependencyDeclaration<F, T>) {
    (&dependency.name, dependency)
}
