//! Adapter: the settings of a field attribute in the order written, with
//! each setting whose value is a type taken out of them for the adapter to
//! read, since darling cannot read a type such as `Cache<Order>`.

use darling::ast::NestedMeta;
use itertools::{Either, Itertools};
use proc_macro2::TokenStream;
use strum::{EnumIter, EnumString, IntoEnumIterator};
use syn::Token;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::context_meta::ContextMeta;
use super::error_meta::ErrorMeta;
use super::implementation_meta::{ImplementationKey, ImplementationMeta};
use super::macro_groups::without_macro_groups;
use super::plain_names::plain_named;
use super::unreadable_attribute::{Place, Placed, WrittenSetting};
use super::written::{Written, placed_or_refused};
use crate::adapters::syntax::ident_word;
use crate::domain::{ArgumentProblem, SettingList};

#[derive(Default)]
pub(super) struct FieldSettings {
    /// Every setting darling reads, each at its place among all of them.
    pub(super) settings: Vec<WrittenSetting>,
    pub(super) implementations: Vec<ImplementationMeta>,
    pub(super) contexts: Vec<ContextMeta>,
    pub(super) errors: Vec<ErrorMeta>,
    /// Each setting syn cannot read, refused in snapfit's words, at it,
    /// and each setting whose value is a type written again beside one.
    pub(super) refused: Vec<Placed<ArgumentProblem>>,
    /// The path of each other setting syn cannot read, at it.
    pub(super) shapes: Vec<Placed<syn::Path>>,
}

/// The words of the settings whose value is a type.
#[derive(EnumString, EnumIter, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
enum TypeSettingWord {
    Implementation,
    Implementations,
    Context,
    Error,
}

impl TypeSettingWord {
    /// The refusal of this setting written more than once.
    fn repeated(self) -> ArgumentProblem {
        match self {
            Self::Implementation => ArgumentProblem::RepeatedImplementation,
            Self::Implementations => ArgumentProblem::RepeatedImplementations,
            Self::Context => ArgumentProblem::RepeatedContext,
            Self::Error => ArgumentProblem::RepeatedError,
        }
    }
}

enum Setting {
    Implementation(ImplementationMeta),
    Context(ContextMeta),
    Error(ErrorMeta),
    Other(NestedMeta),
}

impl FieldSettings {
    /// The settings between the parentheses of `list`, a field attribute,
    /// read whole, each at the place `placed_or_refused` gives it.
    pub(super) fn read(tokens: &TokenStream, list: SettingList) -> syn::Result<Self> {
        let tokens = without_macro_groups(tokens.clone());
        let whole = Punctuated::<Setting, Token![,]>::parse_terminated
            .parse2(tokens.clone())
            .map(Punctuated::into_iter)
            .map(Iterator::collect);
        let Written {
            settings,
            refused,
            shapes,
        } = placed_or_refused(&tokens, whole, syn::parse2::<Setting>, list)?;
        let read = settings.into_iter().fold(Self::default(), Self::kept);
        let (typed, shapes): (Vec<_>, Vec<_>) =
            shapes.into_iter().partition_map(type_setting_or_other);
        let repeated = TypeSettingWord::iter()
            .filter_map(|word| read.repeated_beside_shapes(word, &typed))
            .map(|problem| Placed::new(Place::Attribute, problem));
        Ok(Self {
            refused: refused.into_iter().chain(repeated).collect(),
            shapes,
            ..read
        })
    }

    /// The refusal of `word` as written again, in its own words, when the
    /// settings that read and those refused in their shape, `typed`, write
    /// it more than once, and those that read do not already.
    fn repeated_beside_shapes(
        &self,
        word: TypeSettingWord,
        typed: &[TypeSettingWord],
    ) -> Option<ArgumentProblem> {
        let read = match word {
            TypeSettingWord::Implementation => self.implementations.iter().filter(is_one).count(),
            TypeSettingWord::Implementations => {
                self.implementations.iter().filter(is_several).count()
            }
            TypeSettingWord::Context => self.contexts.len(),
            TypeSettingWord::Error => self.errors.len(),
        };
        let shaped = typed.iter().filter(|written| **written == word).count();
        (read < 2 && read + shaped >= 2).then(|| word.repeated())
    }

    /// The settings with `setting` kept where it is read.
    fn kept(mut self, Placed { place, value }: Placed<Setting>) -> Self {
        match value {
            Setting::Implementation(meta) => self.implementations.push(meta),
            Setting::Context(meta) => self.contexts.push(meta),
            Setting::Error(meta) => self.errors.push(meta),
            Setting::Other(meta) => self.settings.push(WrittenSetting::new(place, meta)),
        }
        self
    }
}

impl Parse for Setting {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let Some(word) = type_setting_word(input) else {
            return input.parse().map(plain_named).map(Self::Other);
        };
        input.parse::<syn::Ident>()?;
        match word {
            TypeSettingWord::Implementation => {
                ImplementationMeta::parse_value(ImplementationKey::One, input)
                    .map(Self::Implementation)
            }
            TypeSettingWord::Implementations => {
                ImplementationMeta::parse_value(ImplementationKey::Several, input)
                    .map(Self::Implementation)
            }
            TypeSettingWord::Context => ContextMeta::parse_value(input).map(Self::Context),
            TypeSettingWord::Error => ErrorMeta::parse_value(input).map(Self::Error),
        }
    }
}

fn is_one(meta: &&ImplementationMeta) -> bool {
    meta.key.is_one()
}

fn is_several(meta: &&ImplementationMeta) -> bool {
    meta.key.is_several()
}

/// The word a shape's path names, when it is a setting whose value is a
/// type; otherwise the shape.
fn type_setting_or_other(shape: Placed<syn::Path>) -> Either<TypeSettingWord, Placed<syn::Path>> {
    match shape.value.get_ident().and_then(ident_word) {
        Some(word) => Either::Left(word),
        None => Either::Right(shape),
    }
}

/// The word the setting ahead starts with, when its value is a type.
fn type_setting_word(input: ParseStream<'_>) -> Option<TypeSettingWord> {
    ident_word(&input.fork().parse::<syn::Ident>().ok()?)
}

#[cfg(test)]
mod tests;
