//! Error: why a container's or a field's snapfit attributes cannot be read,
//! are missing or repeated, or hold a setting that was removed.

use thiserror::Error;

use super::ArgumentProblem;
use crate::domain::names::DependencyName;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum AttributeProblem {
    #[error("{problem}")]
    Container { problem: ArgumentProblem },
    #[error("field '{dependency}': {problem}")]
    Field {
        dependency: DependencyName,
        problem: ArgumentProblem,
    },
    #[error(
        "field '{dependency}' has no snapfit attribute; add #[singleton] to have the container build it once, or #[transient] for a fresh value on every get"
    )]
    Unannotated { dependency: DependencyName },
    #[error(
        "the setting 'mode' was removed in snapfit 0.5.0, since a container is async when one of its singletons is async; remove mode"
    )]
    RemovedMode,
    /// The value as written, such as `default`.
    #[error(
        "the setting 'leaf_build' moved in snapfit 0.5.0 into field_defaults, beside the other defaults of the container's fields, where it is written field_defaults(leaf_build = {written})"
    )]
    MovedLeafBuild { written: String },
    #[error("field '{dependency}' cannot declare multiple lifecycle attributes")]
    MultipleLifecycles { dependency: DependencyName },
}

impl AttributeProblem {
    pub(crate) fn subject(&self) -> Option<&DependencyName> {
        match self {
            Self::Field { dependency, .. }
            | Self::Unannotated { dependency }
            | Self::MultipleLifecycles { dependency } => Some(dependency),
            Self::Container { .. } | Self::RemovedMode | Self::MovedLeafBuild { .. } => None,
        }
    }
}
