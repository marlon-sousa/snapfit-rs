//! Adapter: reads an attribute's settings with darling, each name once, and
//! refuses one that does not read together with each setting that does.

use darling::FromMeta;
use darling::ast::NestedMeta;
use derive_new::new;
use proc_macro2::TokenStream;

use super::plain_names::plain_named;
use super::repeats::{self, Repeats};
use crate::adapters::syntax::settings;
use crate::domain::ArgumentProblem;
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

/// The settings between an attribute's parentheses, read as darling reads
/// them, each at its place, and each named by its plain word.
pub(in crate::adapters::inbound) fn written_settings(
    tokens: TokenStream,
) -> Result<Vec<WrittenSetting>, ArgumentProblem> {
    let whole = NestedMeta::parse_meta_list(tokens.clone()).map_err(unreadable)?;
    let plain = whole.into_iter().map(plain_named).collect();
    Ok(placed_settings(&tokens, plain, syn::parse2::<NestedMeta>))
}

/// `whole`, the settings the attribute's own reading gives, each at its
/// position as the outbound adapter counts it, when each piece `settings`
/// gives reads as one setting with `read_piece` and there are as many;
/// otherwise each at the attribute, since the two would count them
/// differently.
pub(super) fn placed_settings<S>(
    tokens: &TokenStream,
    whole: Vec<S>,
    read_piece: fn(TokenStream) -> syn::Result<S>,
) -> Vec<Placed<S>> {
    let pieces = settings(tokens).into_iter().map(read_piece);
    let counted = pieces.collect::<syn::Result<Vec<S>>>();
    let place = match counted {
        Ok(pieces) if pieces.len() == whole.len() => at_position,
        _ => at_the_attribute,
    };
    whole.into_iter().enumerate().map(place).collect()
}

fn at_position<S>((index, setting): (usize, S)) -> Placed<S> {
    Placed::new(Place::at(index), setting)
}

fn at_the_attribute<S>((_, setting): (usize, S)) -> Placed<S> {
    Placed::new(Place::Attribute, setting)
}

pub(super) fn read_list<Settings: FromMeta>(
    tokens: TokenStream,
) -> Result<ReadAttribute<Settings>, UnreadableAttribute<Settings>> {
    let written = written_settings(tokens).map_err(UnreadableAttribute::whole)?;
    read_nested(&written)
}

/// The settings, each name read once; a setting written again is refused
/// at it, and read alone, so that its own value is checked too. When the
/// first of each name reads, the attribute reads, and the copies' refusals
/// are left beside it; otherwise they follow darling's problems.
pub(super) fn read_nested<Settings: FromMeta>(
    written: &[WrittenSetting],
) -> Result<ReadAttribute<Settings>, UnreadableAttribute<Settings>> {
    let Repeats { kept, again } = repeats::without_repeats(written);
    let repeated: Vec<_> = again
        .iter()
        .flat_map(repeats::copy_refusals::<Settings>)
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
