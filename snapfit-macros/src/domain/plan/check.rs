//! Entity: how a value a sync call builds is checked to be the type the call
//! builds. Plays the role of its parent.

use strum::EnumIs;

use super::Step;
use crate::domain::declaration::Execution;

#[cfg(test)]
mod tests;

/// How a value a sync call builds is checked to be the type the call builds.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Check {
    /// Not checked: a factory's value, which its trait types, or a value
    /// whose field's type already pins it.
    #[default]
    Nothing,
    /// By a `let` naming the type, for a field that names its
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
    /// in a closure wherever the code is async, unless a factory builds it.
    pub(crate) fn check(&self, body: Execution) -> Check {
        if self.call.is_factory() {
            Check::Nothing
        } else if body.is_async() {
            Check::Closure
        } else {
            self.sync_check
        }
    }
}
