//! Entity: what a declaration says of the container as a whole, rather than
//! of one of its fields. Plays the role of its parent.

use derive_new::new;
use strum::EnumIs;

use crate::domain::dispatched_trait::SettingPosition;
use crate::domain::names::TypeName;

/// `parent = ...`, the container a container would extend, a planned feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ParentSetting {
    Named(TypeName),
    /// `parent` written with no value, still a use of the planned feature.
    Bare,
    /// `parent` with brackets after its word instead of `=`, still a use
    /// of the planned feature.
    Enclosed,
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

/// `concurrent_build = ...`: whether the async values of a build are built
/// each as soon as what it needs is, or one after another.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Concurrency {
    #[default]
    Sequential,
    Concurrent,
}

/// The container's `concurrent_build`, with where it is written among the
/// settings of `#[container]`, when the settings can be counted.
#[derive(new, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ConcurrencySetting {
    pub(crate) concurrency: Concurrency,
    pub(crate) position: Option<SettingPosition>,
}

/// Where the container's planned settings, `parent` and `introspection`, are
/// written among the settings of `#[container]`, when they are and the
/// settings can be counted. A position does not mean that the feature is
/// used: `introspection = false` has one.
#[derive(new, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct PlannedPositions {
    pub(crate) parent: Option<SettingPosition>,
    pub(crate) introspection: Option<SettingPosition>,
}
