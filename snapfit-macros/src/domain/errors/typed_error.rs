//! Error: why a transient's `error`, once it reads, cannot be followed.

use thiserror::Error;

use crate::domain::names::DependencyName;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum TypedErrorProblem {
    #[error(
        "field '{dependency}' names an error type but cannot fail; add fallible = true, or remove error"
    )]
    WithoutFallible { dependency: DependencyName },
    #[error(
        "field '{dependency}' names an error type, so the error enums of the getters it can fail in hold a variant named after it in PascalCase, but its name in PascalCase is not an identifier, or is a keyword; rename the field"
    )]
    NoVariantName { dependency: DependencyName },
}

impl TypedErrorProblem {
    pub(crate) fn subject(&self) -> &DependencyName {
        match self {
            Self::WithoutFallible { dependency } | Self::NoVariantName { dependency } => dependency,
        }
    }
}
