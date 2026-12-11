//! Entity: what the places that build a step's value bind to locals of
//! their own, so that a mistake in what builds a transient is the same
//! diagnostic at each. Plays the role of its parent.

use strum::EnumIs;

#[cfg(test)]
mod tests;

/// What every place that builds a step's value binds before handing it on.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Binding {
    /// A singleton, built at one place: nothing.
    #[default]
    Nothing,
    /// A transient a factory builds, whose `build_<field>` already types its
    /// value: what it receives.
    Received,
    /// A transient whose type holds a type macro, which each copy expands
    /// apart, or an `impl Trait`, which no `let` may name: what it receives,
    /// and what it awaits.
    ReceivedAndAwaited,
    /// Any other transient: what it receives, what it awaits, and its value,
    /// typed with its field's type and checked where it is called.
    Everything,
}

impl Binding {
    /// Whether what an async build awaits is bound before it is used.
    pub(crate) fn binds_awaited(self) -> bool {
        matches!(self, Self::ReceivedAndAwaited | Self::Everything)
    }
}
