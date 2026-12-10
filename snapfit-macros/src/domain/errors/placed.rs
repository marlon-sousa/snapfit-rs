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
    /// A setting inside the container's `field_defaults(...)`, at `inner`
    /// among its settings; `outer` is the position of that `field_defaults`
    /// among the container's settings, once it is known.
    FieldDefaults {
        outer: Option<SettingPosition>,
        inner: SettingPosition,
    },
}

impl SettingPlace {
    /// This place, inside the container's setting `outer` when this place is
    /// inside a `field_defaults` whose own position was not yet known;
    /// otherwise `outer`.
    fn within(self, outer: Self) -> Self {
        match (self, outer) {
            (Self::FieldDefaults { outer: None, inner }, Self::Container(position)) => {
                Self::FieldDefaults {
                    outer: Some(position),
                    inner,
                }
            }
            _ => outer,
        }
    }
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
    /// The error, about the setting at `place`. An error about a setting
    /// inside `field_defaults` placed again at a setting of the container is
    /// about that setting inside the `field_defaults` there.
    pub(crate) fn at_setting(self, place: SettingPlace) -> Self {
        let (place, problem) = match self {
            Self::Placed(placed) => (placed.place.within(place), placed.problem),
            other => (place, Box::new(other)),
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
