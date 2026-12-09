//! Adapter: reads an attribute's settings with darling, each name once, and
//! refuses one that does not read together with each setting that does.

use darling::FromMeta;
use darling::ast::NestedMeta;
use derive_new::new;
use proc_macro2::TokenStream;
use syn::ext::IdentExt;

use super::repeats::{self, Repeats};
use crate::adapters::syntax::settings;
use crate::domain::{ArgumentProblem, DomainError, SettingPlace, SettingPosition};

/// A setting as the user wrote it, at its place among the attribute's
/// settings, or at the attribute's when its place cannot be counted.
pub(in crate::adapters::inbound) type WrittenSetting = Placed<NestedMeta>;

/// What a problem, or settings read alone, are about: the attribute as a
/// whole, or one of its settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum Place {
    Attribute,
    Setting(SettingPosition),
}

impl Place {
    /// The setting at `index` among the attribute's settings.
    pub(in crate::adapters::inbound) fn at(index: usize) -> Self {
        Self::Setting(SettingPosition::new(index))
    }

    /// The setting's position, none for the attribute as a whole.
    pub(in crate::adapters::inbound) fn position(self) -> Option<SettingPosition> {
        match self {
            Self::Attribute => None,
            Self::Setting(position) => Some(position),
        }
    }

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
/// them, each at its place, and each named by its plain word.
pub(in crate::adapters::inbound) fn written_settings(
    tokens: TokenStream,
) -> Result<Vec<WrittenSetting>, ArgumentProblem> {
    let whole = NestedMeta::parse_meta_list(tokens.clone()).map_err(unreadable)?;
    let plain = whole.into_iter().map(plain_named).collect();
    Ok(placed_settings(&tokens, plain, syn::parse2::<NestedMeta>))
}

/// `setting`, its name written as rustc reads it: `r#build` is `build`,
/// which darling, comparing the text, would not know.
pub(super) fn plain_named(setting: NestedMeta) -> NestedMeta {
    let NestedMeta::Meta(mut meta) = setting else {
        return setting;
    };
    let path = match &mut meta {
        syn::Meta::Path(path) => path,
        syn::Meta::List(list) => &mut list.path,
        syn::Meta::NameValue(assigned) => &mut assigned.path,
    };
    path.segments
        .iter_mut()
        .for_each(|segment| segment.ident = segment.ident.unraw());
    NestedMeta::Meta(meta)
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
    setting.value.clone()
}

/// A setting read as if it were the only one, at its place; one that does
/// not read even alone is already in darling's problem with the others. This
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
