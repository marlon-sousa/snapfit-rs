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
    /// By a `let` naming the type, for a singleton that names its
    /// `implementation`, whose value no other type pins.
    Let,
    /// As the return of a closure called where it is written, whose body is
    /// not async, so that rustc suggests no `.await` inside the user's
    /// tokens, and every place that builds a transient writes the same
    /// diagnostic.
    Closure,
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
