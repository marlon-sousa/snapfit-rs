//! Error: a problem of one setting of the container's attribute or of a
//! field's, or of one of a field's several lifecycle attributes, with where
//! that setting or attribute is, for the diagnostic to point at.

use thiserror::Error;

use super::DomainError;
use crate::domain::dispatched_trait::SettingPosition;
use crate::domain::names::DependencyName;

#[cfg(test)]
mod tests;

/// Which attribute's setting a problem is about, and its position among
/// that attribute's settings, or, for a field that declares several
/// lifecycle attributes, which of them it is about.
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
    /// A setting, or the whole attribute when `setting` is none, of one of
    /// the lifecycle attributes of a field that declares several.
    Lifecycle {
        attribute: LifecyclePosition,
        setting: Option<SettingPosition>,
    },
}

/// Where a lifecycle attribute is among the field's `#[singleton]` and
/// `#[transient]` attributes, counted from 0, in the order written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LifecyclePosition(pub(crate) usize);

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

/// Another part's problem, about one setting, or one of a field's several
/// lifecycle attributes. Only `DomainError::at_setting` makes one, so that
/// it never holds another.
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
    /// The error, about the setting, or the lifecycle attribute, at `place`.
    /// An error about a setting inside `field_defaults` placed again at a
    /// setting of the container is about that setting inside the
    /// `field_defaults` there.
    pub(crate) fn at_setting(self, place: SettingPlace) -> Self {
        let (place, problem) = match self {
            Self::Placed(placed) => (placed.place.within(place), placed.problem),
            other => (place, Box::new(other)),
        };
        Self::Placed(PlacedProblem { place, problem })
    }

    /// The error, about the container's setting at `position`, or about the
    /// container when the place of the setting is not known.
    pub(crate) fn at_container_setting(self, position: Option<SettingPosition>) -> Self {
        match position {
            Some(position) => self.at_setting(SettingPlace::Container(position)),
            None => self,
        }
    }

    /// The error, about the field's lifecycle attribute at `attribute`: at
    /// the setting of that attribute it was about, if any, or at the whole
    /// attribute.
    pub(crate) fn in_lifecycle_attribute(self, attribute: LifecyclePosition) -> Self {
        let setting = match self.setting_place() {
            Some(SettingPlace::Field(position)) => Some(position),
            _ => None,
        };
        self.at_setting(SettingPlace::Lifecycle { attribute, setting })
    }

    /// The setting, or the lifecycle attribute, the error is about, if it is
    /// about one.
    pub(crate) fn setting_place(&self) -> Option<SettingPlace> {
        match self {
            Self::Placed(placed) => Some(placed.place),
            _ => None,
        }
    }
}
