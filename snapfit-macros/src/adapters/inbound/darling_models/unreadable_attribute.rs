//! Adapter: reads an attribute's settings with darling, each name once, and
//! refuses one that does not read together with each setting that does.

use darling::FromMeta;
use darling::ast::NestedMeta;
use derive_new::new;
use proc_macro2::TokenStream;

use super::repeats;
use crate::domain::ArgumentProblem;

/// An attribute refused, for darling's problem with its settings or for a
/// setting written again, with each of its settings that reads on its own,
/// whose problems the first refusal leaves out.
#[derive(new, Debug)]
pub(in crate::adapters::inbound) struct UnreadableAttribute<Settings> {
    pub(in crate::adapters::inbound) problem: ArgumentProblem,
    /// The refusal of each setting written again after the first.
    #[new(default)]
    pub(in crate::adapters::inbound) repeated: Vec<ArgumentProblem>,
    /// One value per readable setting, holding that setting alone, in the order written.
    #[new(default)]
    pub(in crate::adapters::inbound) settings: Vec<Settings>,
}

pub(super) fn read_list<Settings: FromMeta>(
    tokens: TokenStream,
) -> Result<Settings, UnreadableAttribute<Settings>> {
    let nested = NestedMeta::parse_meta_list(tokens)
        .map_err(unreadable)
        .map_err(UnreadableAttribute::new)?;
    read_nested(&nested)
}

/// The settings, each name read once; a setting written again is refused
/// beside whatever else is wrong, and read alone, so that its own value is
/// checked too.
pub(super) fn read_nested<Settings: FromMeta>(
    nested: &[NestedMeta],
) -> Result<Settings, UnreadableAttribute<Settings>> {
    let (kept, again) = repeats::without_repeats(nested);
    let (problems, read_again): (Vec<_>, Vec<_>) =
        again.iter().map(repeats::read_copy::<Settings>).unzip();
    let mut repeated = problems.into_iter().flatten();
    let read_again = read_again.into_iter().flatten();
    match (Settings::from_list(&kept), repeated.next()) {
        (Ok(settings), None) => Ok(settings),
        (Ok(settings), Some(first)) => Err(UnreadableAttribute {
            problem: first,
            repeated: repeated.collect(),
            settings: std::iter::once(settings).chain(read_again).collect(),
        }),
        (Err(err), first) => Err(UnreadableAttribute {
            problem: unreadable(err),
            repeated: first.into_iter().chain(repeated).collect(),
            settings: kept
                .iter()
                .filter_map(read_alone)
                .chain(read_again)
                .collect(),
        }),
    }
}

/// A setting darling read with the others, read as if it were the only one;
/// one that does not read even alone is already in darling's problem with
/// them. This holds only while every field of the settings is
/// `#[darling(default)]`.
fn read_alone<Settings: FromMeta>(setting: &NestedMeta) -> Option<Settings> {
    Settings::from_list(std::slice::from_ref(setting)).ok()
}

pub(super) fn unreadable(err: impl std::fmt::Display) -> ArgumentProblem {
    ArgumentProblem::Unreadable(err.to_string())
}
