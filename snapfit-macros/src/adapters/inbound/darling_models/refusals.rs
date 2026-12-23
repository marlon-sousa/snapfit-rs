//! Adapter: the refusal of a setting that does not read alone, in snapfit's
//! words when its list has no setting of its name, and otherwise in
//! darling's. Plays the role of its parent.

use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::path_to_string;

use super::unreadable_attribute::{Placed, WrittenSetting};
use crate::domain::{ArgumentProblem, SettingList, UnknownSetting};

/// The refusal of `setting`, written in `list`, at it, if it does not read
/// alone.
pub(super) fn refusal<Settings: FromMeta>(
    setting: &WrittenSetting,
    list: SettingList,
) -> Option<Placed<ArgumentProblem>> {
    let err = Settings::from_list(std::slice::from_ref(&setting.value)).err()?;
    let problem = match setting_name(&setting.value) {
        Some(name) if is_unknown(&name, &err) => {
            ArgumentProblem::Unknown(UnknownSetting::new(name, list))
        }
        _ => unreadable(err),
    };
    Some(Placed::new(setting.place, problem))
}

/// The words of darling or syn for what they could not read.
pub(super) fn unreadable(err: impl std::fmt::Display) -> ArgumentProblem {
    ArgumentProblem::Unreadable(err.to_string())
}

/// Whether darling refused the setting for its name, in the words its own
/// `unknown_field` writes, which only its private kind otherwise tells.
pub(super) fn is_unknown(name: &str, err: &darling::Error) -> bool {
    err.to_string()
        .starts_with(&darling::Error::unknown_field(name).to_string())
}

/// The name a setting is written with, such as `crate` in `crate = di`, as
/// darling spells it; a literal has none.
pub(super) fn setting_name(setting: &NestedMeta) -> Option<String> {
    match setting {
        NestedMeta::Meta(meta) => Some(path_to_string(meta.path())),
        NestedMeta::Lit(_) => None,
    }
}

#[cfg(test)]
mod tests;
