//! Error: why a container's or a field's snapfit attributes cannot be read,
//! or are missing or repeated.

use derive_more::Display;
use thiserror::Error;

use super::ArgumentProblem;
use crate::domain::Lifecycle;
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
    #[error("field '{dependency}' has {written}; keep one")]
    MultipleLifecycles {
        dependency: DependencyName,
        written: SeveralLifecycles,
    },
}

impl AttributeProblem {
    pub(crate) fn subject(&self) -> Option<&DependencyName> {
        match self {
            Self::Field { dependency, .. }
            | Self::Unannotated { dependency }
            | Self::MultipleLifecycles { dependency, .. } => Some(dependency),
            Self::Container { .. } => None,
        }
    }
}

/// The lifecycle attributes of a field that writes several.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum SeveralLifecycles {
    #[display("both #[{}] and #[{}]", Lifecycle::Singleton, Lifecycle::Transient)]
    Both,
    #[display("#[{_0}] more than once")]
    Repeated(Lifecycle),
}
