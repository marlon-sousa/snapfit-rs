//! Adapter: what a problem, or settings read alone, are about: the attribute
//! as a whole, or one of its settings. Plays the role of its parent.

use derive_new::new;

use crate::domain::{DomainError, SettingPlace, SettingPosition};

/// What a problem, or settings read alone, are about: the attribute as a
/// whole, or one of its settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum Place {
    Attribute,
    Setting(SettingPosition),
}

impl Place {
    /// The setting at `index` among the attribute's settings.
    pub(in crate::adapters::inbound) fn at(index: usize) -> Self {
        Self::Setting(SettingPosition::new(index))
    }

    /// The setting's position, none for the attribute as a whole.
    pub(in crate::adapters::inbound) fn position(self) -> Option<SettingPosition> {
        match self {
            Self::Attribute => None,
            Self::Setting(position) => Some(position),
        }
    }

    /// `error`, about this place: at the setting, when it is one, of the
    /// attribute `of` names.
    pub(in crate::adapters::inbound) fn locate(
        self,
        error: DomainError,
        of: fn(SettingPosition) -> SettingPlace,
    ) -> DomainError {
        match self {
            Self::Attribute => error,
            Self::Setting(position) => error.at_setting(of(position)),
        }
    }
}

/// `value`, with what it is about.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct Placed<T> {
    pub(in crate::adapters::inbound) place: Place,
    pub(in crate::adapters::inbound) value: T,
}
