//! Policy: what the places that build a step's value bind, so that a
//! mistake in what builds a transient is one error. Plays the role of its
//! parent.

use crate::domain::{Binding, Call, Lifecycle, TypeSpelling};

#[cfg(test)]
mod tests;

/// What every place that builds a value of `lifecycle`, by `call`, whose
/// field's type is written as `spelling`, binds (SPEC.md, §4.A).
pub(super) fn binding(lifecycle: Lifecycle, call: &Call, spelling: TypeSpelling) -> Binding {
    match (lifecycle, call) {
        (Lifecycle::Singleton, _) => Binding::Nothing,
        (Lifecycle::Transient, Call::Factory) => Binding::Received,
        (Lifecycle::Transient, Call::Constructor { .. } | Call::Builder { .. }) => match spelling {
            TypeSpelling::Written => Binding::Everything,
            TypeSpelling::ThroughMacro | TypeSpelling::Unnameable => Binding::ReceivedAndAwaited,
        },
    }
}
