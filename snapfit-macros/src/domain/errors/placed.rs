//! Error: a problem of one setting of the container's attribute or of a
//! field's, with where that setting is, for the diagnostic to point at.

use thiserror::Error;

use super::DomainError;
use crate::domain::dispatched_trait::SettingPosition;
use crate::domain::names::DependencyName;

#[cfg(test)]
mod tests;

/// Which attribute's setting a problem is about, and its position among
/// that attribute's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingPlace {
    Container(SettingPosition),
    /// A setting of the attribute of the field the problem is about.
    Field(SettingPosition),
}

/// Another part's problem, about one setting. Only `DomainError::at_setting`
/// makes one, so that it never holds another.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[error("{problem}")]
pub(crate) struct PlacedProblem {
    place: SettingPlace,
    problem: Box<DomainError>,
}

impl PlacedProblem {
    /// The dependency the placed problem is about, if any.
    pub(crate) fn subject(&self) -> Option<&DependencyName> {
        self.problem.subject()
    }
}

impl DomainError {
    /// The error, about the setting at `place`.
    pub(crate) fn at_setting(self, place: SettingPlace) -> Self {
        let problem = match self {
            Self::Placed(placed) => placed.problem,
            other => Box::new(other),
        };
        Self::Placed(PlacedProblem { place, problem })
    }

    /// The setting the error is about, if it is about one.
    pub(crate) fn setting_place(&self) -> Option<SettingPlace> {
        match self {
            Self::Placed(placed) => Some(placed.place),
            _ => None,
        }
    }
}
