//! Entity: how a transient's getter reports the first failure of its value.
//! Plays the role of its parent.

use std::rc::Rc;

use strum::EnumIs;

use super::Step;

/// How a transient's getter reports the first failure of its value.
#[derive(EnumIs, Debug, PartialEq, Eq, Default)]
pub(crate) enum ErrorReport<F> {
    /// Boxed into `BuildError`, also when the value cannot fail.
    #[default]
    Boxed,
    /// In the getter's own error enum: the fallible steps of the chain it
    /// receives as fresh values, in construction order, each once. The step
    /// itself follows them when it can fail itself.
    Typed(Vec<Rc<Step<F>>>),
}
