//! Adapter: reads an attribute's settings with darling, each name once, and
//! refuses one that does not read together with each setting that does.

use darling::FromMeta;
use darling::ast::NestedMeta;
use derive_new::new;
use proc_macro2::TokenStream;

use super::repeats::{self, Repeats};
use super::written::{Written, written_settings};
use crate::domain::{ArgumentProblem, SettingList};
use darling_refusals::darling_refusals;

mod darling_refusals;

pub(in crate::adapters::inbound) use super::placed::{Place, Placed};

/// A setting as the user wrote it, at its place among the attribute's
/// settings, or at the attribute's when its place cannot be counted.
pub(in crate::adapters::inbound) type WrittenSetting = Placed<NestedMeta>;

/// An attribute read: the first setting of each name, read together, with
/// the refusal of each setting written again, at it, and each copy that
/// reads alone, whose problems the refusals leave out.
/// Built with `new` from the settings alone, with no setting written again.
#[derive(Debug, new)]
pub(in crate::adapters::inbound) struct ReadAttribute<Settings> {
    pub(in crate::adapters::inbound) settings: Settings,
    #[new(default)]
    pub(in crate::adapters::inbound) repeated: Vec<Placed<ArgumentProblem>>,
    #[new(default)]
    pub(in crate::adapters::inbound) copies: Vec<Placed<Settings>>,
}

/// An attribute refused, for darling's problems with its settings, with
/// each setting written again after them, and each of its settings that
/// reads on its own, whose problems the first refusal leaves out.
#[derive(Debug)]
pub(in crate::adapters::inbound) struct UnreadableAttribute<Settings> {
    pub(in crate::adapters::inbound) problem: Placed<ArgumentProblem>,
    /// Every other refusal: each further problem darling finds, then each
    /// setting written again after the first, at it.
    pub(in crate::adapters::inbound) further: Vec<Placed<ArgumentProblem>>,
    /// The settings darling read together, or each setting read alone, in
    /// the order written.
    pub(in crate::adapters::inbound) settings: Vec<Placed<Settings>>,
}

impl<Settings> UnreadableAttribute<Settings> {
    /// The attribute refused as a whole, for `problem`, with no setting rescued.
    pub(in crate::adapters::inbound) fn whole(problem: ArgumentProblem) -> Self {
        Self {
            problem: Placed::new(Place::Attribute, problem),
            further: Vec::new(),
            settings: Vec::new(),
        }
    }
}

pub(super) fn read_list<Settings: FromMeta>(
    tokens: TokenStream,
) -> Result<ReadAttribute<Settings>, UnreadableAttribute<Settings>> {
    let Written {
        settings,
        refused,
        shapes,
    } = written_settings(tokens, SettingList::Container).map_err(UnreadableAttribute::whole)?;
    let alone = settings.iter().filter_map(read_alone).collect();
    with_refusals(read_nested(&settings, &shapes), refused, alone)
}

/// `read`, refused first for each of `refused`, settings syn cannot read
/// that snapfit names, when there are any, with the settings that read as
/// `alone` gives them, each read alone at its place; a setting written
/// again is refused after them.
pub(super) fn with_refusals<Settings>(
    read: Result<ReadAttribute<Settings>, UnreadableAttribute<Settings>>,
    refused: Vec<Placed<ArgumentProblem>>,
    alone: Vec<Placed<Settings>>,
) -> Result<ReadAttribute<Settings>, UnreadableAttribute<Settings>> {
    let mut refused = refused.into_iter();
    let Some(problem) = refused.next() else {
        return read;
    };
    Err(match read {
        Ok(read) => UnreadableAttribute {
            problem,
            further: refused.chain(read.repeated).collect(),
            settings: alone,
        },
        Err(unreadable) => UnreadableAttribute {
            problem,
            further: refused
                .chain(std::iter::once(unreadable.problem))
                .chain(unreadable.further)
                .collect(),
            settings: alone,
        },
    })
}

/// The settings, each name read once; a setting written again is refused
/// at it, and read alone, so that its own value is checked too. When the
/// first of each name reads, the attribute reads, and the copies' refusals
/// are left beside it; otherwise they follow darling's problems.
pub(super) fn read_nested<Settings: FromMeta>(
    written: &[WrittenSetting],
    shapes: &[Placed<syn::Path>],
) -> Result<ReadAttribute<Settings>, UnreadableAttribute<Settings>> {
    let Repeats {
        kept,
        again,
        named_again,
    } = repeats::without_repeats(written, shapes);
    let repeated: Vec<_> = again
        .iter()
        .flat_map(repeats::copy_refusals::<Settings>)
        .chain(
            named_again
                .iter()
                .filter_map(repeats::named_again_refusal::<Settings>),
        )
        .collect();
    let copies: Vec<_> = again.iter().filter_map(read_alone).collect();
    match Settings::from_list(&metas(&kept)) {
        Ok(settings) => Ok(ReadAttribute {
            settings,
            repeated,
            copies,
        }),
        Err(err) => {
            let (problem, further) = darling_refusals(err);
            Err(UnreadableAttribute {
                problem,
                further: further.into_iter().chain(repeated).collect(),
                settings: kept.iter().filter_map(read_alone).chain(copies).collect(),
            })
        }
    }
}

fn metas(written: &[WrittenSetting]) -> Vec<NestedMeta> {
    written.iter().map(meta).collect()
}

fn meta(setting: &WrittenSetting) -> NestedMeta {
    setting.value.clone()
}

/// A setting read as if it were the only one, at its place; one that does
/// not read even alone is already among darling's problems with the others. This
/// holds only while every field of the settings is `#[darling(default)]`.
pub(in crate::adapters::inbound) fn read_alone<Settings: FromMeta>(
    setting: &WrittenSetting,
) -> Option<Placed<Settings>> {
    let settings = Settings::from_list(std::slice::from_ref(&setting.value)).ok()?;
    Some(Placed::new(setting.place, settings))
}

pub(super) fn unreadable(err: impl std::fmt::Display) -> ArgumentProblem {
    ArgumentProblem::Unreadable(err.to_string())
}

#[cfg(test)]
mod tests;
