//! Policy: what the resolver's walk keeps about each dependency it meets.

use std::rc::Rc;

use strum::{EnumIs, EnumTryAs};

use crate::domain::{Context, DependencyDeclaration, DependencyName, Prerequisite, Step};

/// What visiting one name found.
#[derive(EnumIs, EnumTryAs)]
pub(super) enum Outcome<F> {
    Built(Resolved<F>),
    /// No field of the container has this name.
    Unknown,
    /// Declared, but it or something it needs could not be built.
    Failed,
}

/// A built step, with the context its field declares, which a dependent's
/// own context is compared with.
pub(super) struct Resolved<F> {
    pub(super) step: Rc<Step<F>>,
    pub(super) context: Option<Context>,
}

impl<F> Clone for Resolved<F> {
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

pub(super) fn is_unknown<F>(pair: &(&Prerequisite, &Outcome<F>)) -> bool {
    pair.1.is_unknown()
}

pub(super) fn name_of_outcome<F>(pair: (&Prerequisite, &Outcome<F>)) -> DependencyName {
    pair.0.field.clone()
}
