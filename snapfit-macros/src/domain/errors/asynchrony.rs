//! Error: why a container's async settings cannot be followed.

use thiserror::Error;

use crate::domain::names::ContainerName;

/// What is wrong with a container's async settings, which each variant names.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum AsyncProblem {
    #[error(
        "concurrent_build = true has nothing to build concurrently, because no field of '{0}' is async"
    )]
    NothingToBuildConcurrently(ContainerName),
}
