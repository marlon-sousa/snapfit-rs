//! Test support: an error's words beside the setting it points at, for the
//! tests of a setting's refusals to compare both at once.

use crate::domain::{DomainError, SettingPlace};

pub(crate) fn message_and_place(error: &DomainError) -> (String, Option<SettingPlace>) {
    (error.to_string(), error.setting_place())
}
