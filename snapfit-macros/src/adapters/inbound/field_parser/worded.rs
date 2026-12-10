//! Adapter: what a field writes of a setting that takes `true` or `false`,
//! with the setting's word. Plays the role of its parent.

use crate::domain::FieldSetting;

/// What a field writes of `async` or `fallible`.
#[derive(Default)]
pub(super) enum WordedSetting<T> {
    /// Left out, so the container's field_defaults decide.
    #[default]
    Unwritten,
    /// `<setting> = false`.
    Off(T),
    /// `<setting> = true`, with the setting's word, where the generated code
    /// that follows it is spanned.
    On(T, syn::Ident),
}

impl<T> WordedSetting<T> {
    /// The word of `<setting> = true`, if the field writes it.
    pub(super) fn word(&self) -> Option<syn::Ident> {
        match self {
            Self::On(_, word) => Some(word.clone()),
            Self::Unwritten | Self::Off(_) => None,
        }
    }

    /// What the field writes, without its word.
    pub(super) fn into_setting(self) -> FieldSetting<T> {
        match self {
            Self::Unwritten => FieldSetting::Unwritten,
            Self::Off(value) | Self::On(value, _) => FieldSetting::Written(value),
        }
    }
}
