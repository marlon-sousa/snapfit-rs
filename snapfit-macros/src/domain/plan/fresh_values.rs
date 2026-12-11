//! Entity: how a transient's value builds the fresh async values it
//! receives under `concurrent_build`. Plays the role of its parent.

use strum::EnumIs;

use super::Step;
use crate::domain::declaration::{Concurrency, Fallibility};

#[cfg(test)]
mod tests;

/// How a fresh value is built beside the other fresh values of its
/// dependent under `concurrent_build = true`.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Gathering {
    /// Built where its dependent's call takes it, as without the setting.
    #[default]
    InPlace,
    /// Awaited beside the dependent's other async fresh values, all joined.
    Joined,
}

/// How a getter, or a provider's `get`, builds the fresh values of its chain.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FreshValues {
    /// Each awaited before the next starts.
    OneAfterAnother,
    /// The async ones of each value joined, when none can fail.
    Joined,
    /// Joined, the first failure stopping every build that has not started.
    Drained,
}

impl FreshValues {
    /// Whether a fresh value gathered as `gathering` is built as a future
    /// joined beside the others, which only a value built concurrently does.
    pub(crate) fn joins(self, gathering: Gathering) -> bool {
        !self.is_one_after_another() && gathering.is_joined()
    }
}

impl<F> Step<F> {
    /// How building one value of this step builds its fresh values, under
    /// the container's `concurrency`.
    pub(crate) fn fresh_values(&self, concurrency: Concurrency) -> FreshValues {
        if concurrency.is_sequential() || self.value_gathering.is_in_place() {
            return FreshValues::OneAfterAnother;
        }
        match self.value_fallibility {
            Fallibility::Infallible => FreshValues::Joined,
            Fallibility::Fallible => FreshValues::Drained,
        }
    }

    /// Whether this step's own call, within a value built with `fresh`,
    /// binds what it receives first: to join its async fresh values, or,
    /// when the value drains, to check that no build has failed before it
    /// starts.
    pub(crate) fn gathers(&self, fresh: FreshValues) -> bool {
        match fresh {
            FreshValues::OneAfterAnother => false,
            FreshValues::Joined => self
                .prerequisites
                .iter()
                .any(|link| fresh.joins(link.gathering)),
            FreshValues::Drained => true,
        }
    }

    /// Whether this step's call, within a value built with `fresh`, binds
    /// what it receives first: to gather its fresh values, or because every
    /// place that builds its value binds them.
    pub(crate) fn binds_received(&self, fresh: FreshValues) -> bool {
        self.gathers(fresh) || (!self.binding.is_nothing() && !self.prerequisites.is_empty())
    }
}
