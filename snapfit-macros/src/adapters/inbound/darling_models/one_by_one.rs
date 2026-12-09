//! Adapter: reads the settings of a list one by one, each at its place, so
//! that each problem points at the setting it is about. Plays the role of
//! its parent.

use darling::FromMeta;
use proc_macro2::TokenStream;

use super::repeats::{self, Repeats};
use super::unreadable;
use super::unreadable_attribute::{Placed, WrittenSetting, read_alone, written_settings};
use crate::domain::ArgumentProblem;

/// The settings of a list: each that reads, copies written again included,
/// so that the value of every copy is checked, and the refusal of each that
/// does not read or is written again, at it.
#[derive(Debug)]
pub(in crate::adapters::inbound) struct OneByOne<Settings> {
    pub(in crate::adapters::inbound) read: Vec<Placed<Settings>>,
    pub(in crate::adapters::inbound) refused: Vec<Placed<ArgumentProblem>>,
}

/// The settings between a list's parentheses, each read alone, or why they
/// do not read as settings at all.
pub(in crate::adapters::inbound) fn read_one_by_one<Settings: FromMeta>(
    tokens: TokenStream,
) -> Result<OneByOne<Settings>, ArgumentProblem> {
    let written = written_settings(tokens)?;
    let Repeats { kept, again } = repeats::without_repeats(&written);
    let refused = kept
        .iter()
        .filter_map(refusal::<Settings>)
        .chain(again.iter().flat_map(repeats::copy_refusals::<Settings>))
        .collect();
    let read = written.iter().filter_map(read_alone).collect();
    Ok(OneByOne { read, refused })
}

/// Darling's refusal of a setting read alone, at it, if it does not read.
fn refusal<Settings: FromMeta>(setting: &WrittenSetting) -> Option<Placed<ArgumentProblem>> {
    let err = Settings::from_list(std::slice::from_ref(&setting.value)).err()?;
    Some(Placed::new(setting.place, unreadable(err)))
}

#[cfg(test)]
mod tests;
