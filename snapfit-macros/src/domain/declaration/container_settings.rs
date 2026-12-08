//! Value: the settings of a declaration that belong to the container as a
//! whole, rather than to one of its fields.

use strum::EnumIs;

use crate::domain::names::TypeName;

/// `parent = ...`, the container a container would extend, a planned feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ParentSetting {
    Named(TypeName),
    /// `parent` written with no value, still a use of the planned feature.
    Bare,
}

/// Whether the container struct declares type or lifetime parameters.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TypeParameters {
    #[default]
    None,
    Declared,
}

#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Introspection {
    #[default]
    Off,
    On,
}
