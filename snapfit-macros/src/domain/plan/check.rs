//! Entity: how a value a call builds is checked to be the type the call
//! builds. Plays the role of its parent.

use strum::EnumIs;

use super::Step;
use crate::domain::declaration::Execution;

#[cfg(test)]
mod tests;

/// How a value a call builds, once awaited and unwrapped, is checked to be
/// the type the call builds.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Check {
    /// Not checked: a factory's value, which its trait types, or that of a
    /// transient that names no implementation and whose type, as written,
    /// holds an `impl Trait`, which no `let` may name.
    #[default]
    Nothing,
    /// By a destructuring assignment to a local of the type, for which
    /// rustc 1.97 and 1.85 suggest no edit, such as an `.expect` after
    /// `#[container]` or a `?`, for a singleton, built at one place.
    Assigned,
    /// By the same destructuring assignment, inside a closure called where
    /// it is written, whose body is not async, so that rustc 1.97 suggests
    /// no `.await` inside the user's tokens either, and every place that
    /// builds a transient writes the same diagnostic.
    AssignedInClosure,
    /// By the same assignment, inside such a closure, to a local whose type
    /// a branch that never runs takes from the argument of the container's
    /// hidden function `__snapfit_type_<field>`, whose signature writes it
    /// once, so that a type macro in it is expanded once rather than at
    /// every place that builds a transient.
    AssignedThroughHiddenFunction,
}

impl<F> Step<F> {
    /// How a value of this step, built in code that is `body`, is checked:
    /// as the step says for that code.
    pub(crate) fn check(&self, body: Execution) -> Check {
        match body {
            Execution::Async => self.async_check,
            Execution::Sync => self.sync_check,
        }
    }

    /// Whether a check of this step's value, in sync code or in async code,
    /// names its type through the container's hidden function, which must
    /// then be written.
    pub(crate) fn checks_through_hidden_function(&self) -> bool {
        self.sync_check.is_assigned_through_hidden_function()
            || self.async_check.is_assigned_through_hidden_function()
    }
}
