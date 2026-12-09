//! Entity: what a field says of its own `async` and `fallible`, and what the
//! container's `field_defaults` say for the fields that do not. Plays the
//! role of its parent.

use derive_new::new;
use strum::EnumIs;

use super::{Constructor, Execution, Fallibility};

/// A field's `async` or `fallible`: written on the field, given by the
/// container's `field_defaults`, or left to the default of the setting.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FieldSetting<T> {
    /// Neither the field nor the container's `field_defaults` say it.
    #[default]
    Unwritten,
    /// The field writes it.
    Written(T),
    /// The container's `field_defaults` give it to a field that does not write it.
    Defaulted(T),
}

impl<T: Copy + Default> FieldSetting<T> {
    /// What the setting is, the setting's own default when nothing says it.
    pub(crate) fn value(self) -> T {
        match self {
            Self::Written(value) | Self::Defaulted(value) => value,
            Self::Unwritten => T::default(),
        }
    }

    /// The setting, or `default` when the field does not write it.
    pub(crate) fn or_default_of(self, default: Option<T>) -> Self {
        match (self, default) {
            (Self::Unwritten, Some(value)) => Self::Defaulted(value),
            (setting, _) => setting,
        }
    }
}

impl<T> From<T> for FieldSetting<T> {
    /// The setting as a field writes it.
    fn from(value: T) -> Self {
        Self::Written(value)
    }
}

/// `field_defaults(...)` on `#[container]`: how its fields are built when
/// they do not say.
#[derive(new, Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct FieldDefaults {
    /// `leaf_build = ...`: how a field with no `deps` and no `build` of its
    /// own is built; `new` when left out.
    #[new(default)]
    pub(crate) leaf: Constructor,
    /// `async = ...`, absent when left out.
    #[new(default)]
    pub(crate) execution: Option<Execution>,
    /// `fallible = ...`, absent when left out.
    #[new(default)]
    pub(crate) fallibility: Option<Fallibility>,
}

#[cfg(test)]
mod tests;
