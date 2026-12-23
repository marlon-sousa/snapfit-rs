//! Adapter: the settings between an attribute's brackets, each at its
//! place, with each that syn cannot read but snapfit can name refused in
//! snapfit's words. Plays the role of its parent.

use darling::ast::NestedMeta;
use proc_macro2::TokenStream;

use super::macro_groups::without_macro_groups;
use super::plain_names::{plain_named, plain_path};
use super::refusals::unreadable;
use super::unreadable_attribute::{Place, Placed, WrittenSetting};
use crate::adapters::syntax::{setting_path, settings};
use crate::domain::{ArgumentProblem, SettingList};
use shapes::refused_shape;

mod shapes;

/// The settings that read, each at its place, and the refusal of each that
/// syn cannot read, at it.
#[derive(Debug)]
pub(in crate::adapters::inbound) struct Written<S> {
    pub(in crate::adapters::inbound) settings: Vec<Placed<S>>,
    pub(in crate::adapters::inbound) refused: Vec<Placed<ArgumentProblem>>,
    /// The path each refused setting names, at it, so that a setting
    /// written again beside it is refused as written again.
    pub(in crate::adapters::inbound) shapes: Vec<Placed<syn::Path>>,
}

/// The settings between the parentheses of `list`, read as darling reads
/// them, each at its place, and each named by its plain word.
pub(in crate::adapters::inbound) fn written_settings(
    tokens: TokenStream,
    list: SettingList,
) -> Result<Written<NestedMeta>, ArgumentProblem> {
    let tokens = without_macro_groups(tokens);
    let whole = NestedMeta::parse_meta_list(tokens.clone());
    let written =
        placed_or_refused(&tokens, whole, syn::parse2::<NestedMeta>, list).map_err(unreadable)?;
    Ok(Written {
        settings: written.settings.into_iter().map(plain_setting).collect(),
        ..written
    })
}

fn plain_setting(setting: WrittenSetting) -> WrittenSetting {
    Placed::new(setting.place, plain_named(setting.value))
}

/// The settings `whole` read, each at its place, or, when the attribute does
/// not read whole, each piece `settings` gives read with `read_piece` at its
/// position, and each that does not read refused at it, when snapfit can
/// name what is wrong with every one of them in `list`; otherwise syn's
/// error.
pub(super) fn placed_or_refused<S>(
    tokens: &TokenStream,
    whole: syn::Result<Vec<S>>,
    read_piece: fn(TokenStream) -> syn::Result<S>,
    list: SettingList,
) -> syn::Result<Written<S>> {
    match whole {
        Ok(whole) => Ok(Written {
            settings: placed_settings(tokens, whole, read_piece),
            ..Written::default()
        }),
        Err(err) => rescued(tokens, read_piece, list).ok_or(err),
    }
}

/// Each piece read, or refused in snapfit's words, at its position.
fn rescued<S>(
    tokens: &TokenStream,
    read_piece: fn(TokenStream) -> syn::Result<S>,
    list: SettingList,
) -> Option<Written<S>> {
    let read = settings(tokens)
        .into_iter()
        .map(|piece| read_or_refused(piece, read_piece, list))
        .collect::<Option<Vec<_>>>()?;
    Some(
        read.into_iter()
            .enumerate()
            .fold(Written::default(), Written::with),
    )
}

/// A piece read, or refused in its shape, with the path it names.
enum Piece<S> {
    Read(S),
    Refused {
        problem: ArgumentProblem,
        path: Option<syn::Path>,
    },
}

impl<S> Default for Written<S> {
    fn default() -> Self {
        Self {
            settings: Vec::new(),
            refused: Vec::new(),
            shapes: Vec::new(),
        }
    }
}

impl<S> Written<S> {
    /// These settings with the piece at `index`.
    fn with(mut self, (index, piece): (usize, Piece<S>)) -> Self {
        let place = Place::at(index);
        match piece {
            Piece::Read(setting) => self.settings.push(Placed::new(place, setting)),
            Piece::Refused { problem, path } => {
                self.refused.push(Placed::new(place, problem));
                self.shapes
                    .extend(path.map(|path| Placed::new(place, path)));
            }
        }
        self
    }
}

fn read_or_refused<S>(
    piece: TokenStream,
    read_piece: fn(TokenStream) -> syn::Result<S>,
    list: SettingList,
) -> Option<Piece<S>> {
    match read_piece(piece.clone()) {
        Ok(setting) => Some(Piece::Read(setting)),
        Err(_) => refused_shape(&piece, list).map(|problem| refused_piece(problem, &piece)),
    }
}

/// A piece refused in its shape for `problem`, with the path it names.
fn refused_piece<S>(problem: ArgumentProblem, piece: &TokenStream) -> Piece<S> {
    Piece::Refused {
        problem,
        path: setting_path(piece).map(plain_path),
    }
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

#[cfg(test)]
mod tests;
