//! Policy: what the resolver's walk keeps about each dependency it meets.

use std::rc::Rc;

use crate::domain::{Context, DependencyDeclaration, DependencyName, Prerequisite, Step};

/// What visiting one name found.
pub(super) enum Outcome<F, T> {
    Built(Resolved<F, T>),
    /// No field of the container has this name.
    Unknown,
    /// Declared, but it or something it needs could not be built.
    Failed,
}

impl<F, T> Outcome<F, T> {
    pub(super) fn into_resolved(self) -> Option<Resolved<F, T>> {
        match self {
            Self::Built(resolved) => Some(resolved),
            Self::Unknown | Self::Failed => None,
        }
    }
}

/// A built step, with the context its field declares, which a dependent's
/// own context is compared with.
pub(super) struct Resolved<F, T> {
    pub(super) step: Rc<Step<F>>,
    pub(super) context: Option<Context<T>>,
}

impl<F, T: Clone> Clone for Resolved<F, T> {
    /// Shares the step rather than cloning it, which `F` need not allow.
    fn clone(&self) -> Self {
        Self {
            step: Rc::clone(&self.step),
            context: self.context.clone(),
        }
    }
}

/// A declaration waiting to be built, and where its field is declared.
pub(super) struct Declared<F, T> {
    pub(super) position: usize,
    pub(super) declaration: DependencyDeclaration<F, T>,
}

/// A dependency being built, which the one after it on the path needs.
pub(super) struct OnPath {
    pub(super) position: usize,
    pub(super) name: DependencyName,
}

/// A built step, and where its field is declared.
pub(super) struct Placed<F> {
    pub(super) position: usize,
    pub(super) step: Rc<Step<F>>,
}

pub(super) fn is_unknown<F, T>(pair: &(&Prerequisite, &Outcome<F, T>)) -> bool {
    matches!(pair.1, Outcome::Unknown)
}

pub(super) fn name_of_outcome<F, T>(pair: (&Prerequisite, &Outcome<F, T>)) -> DependencyName {
    pair.0.field.clone()
}
