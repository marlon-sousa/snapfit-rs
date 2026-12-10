//! Adapter: the settings of `builder(...)`, each `start` or `finish` with a
//! function's name, once each. Plays the role of its parent.

use strum::EnumString;

use super::super::single_word;
use crate::adapters::syntax::ident_word;

/// The keys `builder(...)` takes, each naming a function.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
pub(in crate::adapters::inbound) enum BuilderKey {
    Start,
    Finish,
}

/// The settings of `builder(...)` as read: the functions they name, and
/// every setting that is not `start` or `finish` with a function's name,
/// once each.
#[derive(Default)]
pub(in crate::adapters::inbound) struct BuilderSettings {
    pub(in crate::adapters::inbound) start: Option<syn::Ident>,
    pub(in crate::adapters::inbound) finish: Option<syn::Ident>,
    pub(in crate::adapters::inbound) refused: Vec<syn::Expr>,
}

impl BuilderSettings {
    /// `settings`, read one after the other.
    pub(in crate::adapters::inbound) fn read(settings: &[syn::Expr]) -> Self {
        settings.iter().fold(Self::default(), Self::with)
    }

    fn with(mut self, setting: &syn::Expr) -> Self {
        match function_setting(setting) {
            Some((BuilderKey::Start, function)) if self.start.is_none() => {
                self.start = Some(function);
            }
            Some((BuilderKey::Finish, function)) if self.finish.is_none() => {
                self.finish = Some(function);
            }
            _ => self.refused.push(setting.clone()),
        }
        self
    }
}

/// `key = function`, both single words.
fn function_setting(setting: &syn::Expr) -> Option<(BuilderKey, syn::Ident)> {
    let syn::Expr::Assign(assign) = setting else {
        return None;
    };
    let key = ident_word(single_word(&assign.left)?)?;
    let function = single_word(&assign.right)?;
    Some((key, function.clone()))
}
