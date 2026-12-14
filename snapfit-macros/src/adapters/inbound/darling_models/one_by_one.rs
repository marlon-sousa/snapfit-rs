//! Adapter: reads the settings of a list one by one, each at its place, so
//! that each problem points at the setting it is about. Plays the role of
//! its parent.

use darling::FromMeta;
use proc_macro2::TokenStream;

use super::repeats::{self, Repeats};
use super::unreadable;
use super::unreadable_attribute::{Placed, WrittenSetting, read_alone};
use super::written::{Written, written_settings};
use crate::domain::{ArgumentProblem, SettingList};

/// The settings of a list, each read alone at its place: the first of each
/// name that reads, and the refusal of each in a shape snapfit names, then
/// darling's refusal of each that does not read; then each
/// copy written again that reads, so that its value is checked too, and the
/// refusal of each copy.
#[derive(Debug)]
pub(in crate::adapters::inbound) struct OneByOne<Settings> {
    pub(in crate::adapters::inbound) read: Vec<Placed<Settings>>,
    pub(in crate::adapters::inbound) refused: Vec<Placed<ArgumentProblem>>,
    pub(in crate::adapters::inbound) copies: Vec<Placed<Settings>>,
    pub(in crate::adapters::inbound) repeated: Vec<Placed<ArgumentProblem>>,
}

/// The settings between a list's parentheses, each read alone, or why they
/// do not read as settings at all.
pub(in crate::adapters::inbound) fn read_one_by_one<Settings: FromMeta>(
    tokens: TokenStream,
) -> Result<OneByOne<Settings>, ArgumentProblem> {
    let Written {
        settings: written,
        refused: refused_shapes,
        shapes,
    } = written_settings(tokens, SettingList::FieldDefaults)?;
    let Repeats {
        kept,
        again,
        named_again,
    } = repeats::without_repeats(&written, &shapes);
    Ok(OneByOne {
        read: kept.iter().filter_map(read_alone).collect(),
        refused: refused_shapes
            .into_iter()
            .chain(kept.iter().filter_map(refusal::<Settings>))
            .collect(),
        copies: again.iter().filter_map(read_alone).collect(),
        repeated: again
            .iter()
            .flat_map(repeats::copy_refusals::<Settings>)
            .chain(
                named_again
                    .iter()
                    .filter_map(repeats::named_again_refusal::<Settings>),
            )
            .collect(),
    })
}

/// Darling's refusal of a setting read alone, at it, if it does not read.
fn refusal<Settings: FromMeta>(setting: &WrittenSetting) -> Option<Placed<ArgumentProblem>> {
    let err = Settings::from_list(std::slice::from_ref(&setting.value)).err()?;
    Some(Placed::new(setting.place, unreadable(err)))
}

#[cfg(test)]
mod tests;
