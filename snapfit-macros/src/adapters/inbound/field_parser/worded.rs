//! Adapter: what a field writes of a setting that takes `true` or `false`,
//! with the setting's word. Plays the role of its parent.

use crate::domain::FieldSetting;

/// What a field writes of `async` or `fallible`: `Written(true value)` with
/// the setting's word for `<setting> = true`, where the generated code that
/// follows it is spanned, `Written(false value)` for `<setting> = false`,
/// and unwritten when the field leaves the setting out.
#[derive(Default)]
pub(super) struct WordedSetting<T> {
    pub(super) setting: FieldSetting<T>,
    pub(super) word: Option<syn::Ident>,
}

impl<T> WordedSetting<T> {
    /// `<setting> = true`, with its word.
    pub(super) fn on(value: T, word: syn::Ident) -> Self {
        Self {
            setting: value.into(),
            word: Some(word),
        }
    }

    /// `<setting> = false`.
    pub(super) fn off(value: T) -> Self {
        Self {
            setting: value.into(),
            word: None,
        }
    }
}
