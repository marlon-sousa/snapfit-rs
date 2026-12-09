//! Error: why an async dependency cannot be built where it is declared.

use thiserror::Error;

use crate::domain::names::{ContainerName, DependencyName};

/// What is wrong with an async dependency, which each variant names.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum AsyncProblem {
    #[error("transient dependency '{0}' cannot be async because getters are synchronous")]
    Transient(DependencyName),
    #[error(
        "async dependency '{0}' cannot be built with build = default, because Default::default() cannot be awaited; remove async, or build it with build = constructor and the name of an async function in brackets"
    )]
    BuiltByDefault(DependencyName),
    #[error(
        "concurrent_build = true has nothing to build concurrently, because no field of '{0}' is async"
    )]
    NothingToBuildConcurrently(ContainerName),
}

impl AsyncProblem {
    /// The dependency the problem is about, none when it is about the container.
    pub(crate) fn subject(&self) -> Option<&DependencyName> {
        match self {
            Self::Transient(dependency) | Self::BuiltByDefault(dependency) => Some(dependency),
            Self::NothingToBuildConcurrently(_) => None,
        }
    }
}
