//! Policy: the steps of a dependency's prerequisites, and the unknown ones
//! reported. Plays the role of its parent.

use super::Resolver;
use super::refusals::unknown_prerequisites;
use super::walk::{Outcome, Resolved, is_unknown, name_of_outcome};
use crate::domain::{DependencyDeclaration, DependencyName};
use crate::use_cases::repeats::repeats;

impl<F, T: Clone + PartialEq> Resolver<F, T> {
    /// The steps of every prerequisite, or `None` when one of them is unknown
    /// or failed; unknown ones are reported here, each named once, with what
    /// could be wired.
    pub(super) fn prerequisites_of(
        &mut self,
        dependency: &DependencyDeclaration<F, T>,
    ) -> Option<Vec<Resolved<F, T>>> {
        let outcomes: Vec<_> = dependency
            .prerequisites
            .iter()
            .map(|prerequisite| self.visit(&prerequisite.field))
            .collect();
        let missing = repeats(
            dependency
                .prerequisites
                .iter()
                .zip(&outcomes)
                .filter(is_unknown)
                .map(name_of_outcome),
        )
        .distinct;
        if !missing.is_empty() {
            let available = self.others_than(&dependency.name);
            let unknown = unknown_prerequisites(dependency.name.clone(), missing, available);
            self.errors.push(unknown);
        }
        outcomes.into_iter().map(Outcome::into_resolved).collect()
    }

    fn others_than(&self, name: &DependencyName) -> Vec<DependencyName> {
        self.declared
            .iter()
            .filter(|declared| *declared != name)
            .cloned()
            .collect()
    }
}
