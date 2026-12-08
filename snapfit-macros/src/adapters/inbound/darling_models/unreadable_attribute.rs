//! Adapter: reads an attribute's settings with darling, each name once, and
//! refuses one that does not read together with each setting that does.

use darling::FromMeta;
use darling::ast::NestedMeta;
use derive_new::new;
use proc_macro2::TokenStream;

use super::repeats::{self, Repeats};
use crate::adapters::syntax::settings;
use crate::domain::{ArgumentProblem, DomainError, SettingPlace, SettingPosition};

/// A setting as the user wrote it, at its place among the attribute's
/// settings, or at the attribute's when its place cannot be counted.
#[derive(new, Debug, Clone)]
pub(in crate::adapters::inbound) struct WrittenSetting {
    pub(in crate::adapters::inbound) place: Place,
    pub(in crate::adapters::inbound) meta: NestedMeta,
}

/// What a problem, or settings read alone, are about: the attribute as a
/// whole, or one of its settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum Place {
    Attribute,
    Setting(SettingPosition),
}

impl Place {
    /// `error`, about this place: at the setting, when it is one, of the
    /// attribute `of` names.
    pub(in crate::adapters::inbound) fn locate(
        self,
        error: DomainError,
        of: fn(SettingPosition) -> SettingPlace,
    ) -> DomainError {
        match self {
            Self::Attribute => error,
            Self::Setting(position) => error.at_setting(of(position)),
        }
    }
}

/// `value`, with what it is about.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct Placed<T> {
    pub(in crate::adapters::inbound) place: Place,
    pub(in crate::adapters::inbound) value: T,
}

/// An attribute refused, for darling's problem with its settings or for a
/// setting written again, with each of its settings that reads on its own,
/// whose problems the first refusal leaves out.
#[derive(Debug)]
pub(in crate::adapters::inbound) struct UnreadableAttribute<Settings> {
    pub(in crate::adapters::inbound) problem: Placed<ArgumentProblem>,
    /// The refusal of each setting written again after the first, at it.
    pub(in crate::adapters::inbound) repeated: Vec<Placed<ArgumentProblem>>,
    /// The settings darling read together, or each setting read alone, in
    /// the order written.
    pub(in crate::adapters::inbound) settings: Vec<Placed<Settings>>,
}

impl<Settings> UnreadableAttribute<Settings> {
    /// The attribute refused as a whole, for `problem`, with no setting rescued.
    pub(in crate::adapters::inbound) fn whole(problem: ArgumentProblem) -> Self {
        Self {
            problem: Placed::new(Place::Attribute, problem),
            repeated: Vec::new(),
            settings: Vec::new(),
        }
    }
}

/// The settings between an attribute's parentheses, read as darling reads
/// them, each at its place.
pub(in crate::adapters::inbound) fn written_settings(
    tokens: TokenStream,
) -> Result<Vec<WrittenSetting>, ArgumentProblem> {
    let whole = NestedMeta::parse_meta_list(tokens.clone()).map_err(unreadable)?;
    let placed = placed_settings(&tokens, whole, syn::parse2::<NestedMeta>);
    Ok(placed.into_iter().map(written).collect())
}

fn written(setting: Placed<NestedMeta>) -> WrittenSetting {
    WrittenSetting::new(setting.place, setting.value)
}

/// Each of `whole`, the settings the attribute's own reading gives, at its
/// place: at the position the outbound adapter counts it at, when reading
/// each piece `settings` gives, with `read_piece`, gives as many settings,
/// or else at the attribute, since the two would count them differently.
pub(in crate::adapters::inbound) fn placed_settings<S>(
    tokens: &TokenStream,
    whole: Vec<S>,
    read_piece: fn(TokenStream) -> syn::Result<S>,
) -> Vec<Placed<S>> {
    let pieces = settings(tokens).into_iter().map(read_piece);
    match pieces.collect::<syn::Result<Vec<S>>>() {
        Ok(pieces) if pieces.len() == whole.len() => {
            pieces.into_iter().enumerate().map(at_position).collect()
        }
        _ => whole.into_iter().map(at_the_attribute).collect(),
    }
}

fn at_position<S>((index, setting): (usize, S)) -> Placed<S> {
    Placed::new(Place::Setting(SettingPosition::new(index)), setting)
}

fn at_the_attribute<S>(setting: S) -> Placed<S> {
    Placed::new(Place::Attribute, setting)
}

pub(super) fn read_list<Settings: FromMeta>(
    tokens: TokenStream,
) -> Result<Settings, UnreadableAttribute<Settings>> {
    let written = written_settings(tokens).map_err(UnreadableAttribute::whole)?;
    read_nested(&written)
}

/// The settings, each name read once; a setting written again is refused
/// beside whatever else is wrong, and read alone, so that its own value is
/// checked too.
pub(super) fn read_nested<Settings: FromMeta>(
    written: &[WrittenSetting],
) -> Result<Settings, UnreadableAttribute<Settings>> {
    let Repeats { kept, again } = repeats::without_repeats(written);
    let mut repeated = again.iter().flat_map(repeats::copy_refusals::<Settings>);
    let read_again = again.iter().filter_map(read_alone);
    let first = repeated.next();
    match Settings::from_list(&metas(&kept)) {
        Ok(settings) => match first {
            None => Ok(settings),
            Some(first) => Err(UnreadableAttribute {
                problem: first,
                repeated: repeated.collect(),
                settings: std::iter::once(Placed::new(Place::Attribute, settings))
                    .chain(read_again)
                    .collect(),
            }),
        },
        Err(err) => Err(UnreadableAttribute {
            problem: Placed::new(Place::Attribute, unreadable(err)),
            repeated: first.into_iter().chain(repeated).collect(),
            settings: kept
                .iter()
                .filter_map(read_alone)
                .chain(read_again)
                .collect(),
        }),
    }
}

fn metas(written: &[WrittenSetting]) -> Vec<NestedMeta> {
    written.iter().map(meta).collect()
}

fn meta(setting: &WrittenSetting) -> NestedMeta {
    setting.meta.clone()
}

/// A setting read as if it were the only one, at its place; one that does
/// not read even alone is already in darling's problem with the others. This
/// holds only while every field of the settings is `#[darling(default)]`.
pub(in crate::adapters::inbound) fn read_alone<Settings: FromMeta>(
    setting: &WrittenSetting,
) -> Option<Placed<Settings>> {
    let settings = Settings::from_list(std::slice::from_ref(&setting.meta)).ok()?;
    Some(Placed::new(setting.place, settings))
}

pub(super) fn unreadable(err: impl std::fmt::Display) -> ArgumentProblem {
    ArgumentProblem::Unreadable(err.to_string())
}

#[cfg(test)]
mod tests;
