//! Entity: how a value a call builds, or awaits, is checked to be the type
//! the call builds. Plays the role of its parent.

use strum::EnumIs;

use super::Step;
use crate::domain::declaration::Execution;

#[cfg(test)]
mod tests;

/// How a value a call builds, or awaits, is checked to be the type the call
/// builds.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Check {
    /// Not checked: a factory's value, which its trait types, a value
    /// whose field's type already pins it, or one whose type, an
    /// `impl Trait`, nothing may name.
    #[default]
    Nothing,
    /// By a destructuring assignment to a local of the type, for which
    /// rustc 1.97 and 1.85 suggest no `.expect` after `#[container]`, for a
    /// singleton that names its `implementation`, whose value no other type
    /// pins.
    Assigned,
    /// As the return of a closure called where it is written, whose body is
    /// not async, so that rustc 1.97 suggests no `.await` inside the user's
    /// tokens, and every place that builds a transient writes the same
    /// diagnostic, for a field that names no `implementation`.
    Closure,
    /// By the same destructuring assignment, inside a closure called where
    /// it is written, for a field that names its `implementation`, so that
    /// rustc 1.97 suggests neither an `.await` nor an `.expect`, rustc 1.85
    /// no `.expect`, and every place that builds a transient writes the same
    /// diagnostic.
    AssignedInClosure,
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
}
