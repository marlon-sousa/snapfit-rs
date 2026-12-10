//! Adapter: the settings of a field attribute in the order written, with
//! each setting whose value is a type taken out of them for the adapter to
//! read, since darling cannot read a type such as `Cache<Order>`.

use darling::ast::NestedMeta;
use proc_macro2::TokenStream;
use strum::EnumString;
use syn::Token;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::context_meta::ContextMeta;
use super::error_meta::ErrorMeta;
use super::implementation_meta::{ImplementationKey, ImplementationMeta};
use super::plain_names::plain_named;
use super::unreadable_attribute::{Placed, WrittenSetting, placed_settings};
use crate::adapters::syntax::ident_word;

#[derive(Default)]
pub(super) struct FieldSettings {
    /// Every setting darling reads, each at its place among all of them.
    pub(super) settings: Vec<WrittenSetting>,
    pub(super) implementations: Vec<ImplementationMeta>,
    pub(super) contexts: Vec<ContextMeta>,
    pub(super) errors: Vec<ErrorMeta>,
}

/// The words of the settings whose value is a type.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
enum TypeSettingWord {
    Implementation,
    Implementations,
    Context,
    Error,
}

enum Setting {
    Implementation(ImplementationMeta),
    Context(ContextMeta),
    Error(ErrorMeta),
    Other(NestedMeta),
}

impl FieldSettings {
    /// The settings between a field attribute's parentheses, read whole,
    /// each at the place `placed_settings` gives it.
    pub(super) fn read(tokens: &TokenStream) -> syn::Result<Self> {
        let whole = Punctuated::<Setting, Token![,]>::parse_terminated.parse2(tokens.clone())?;
        let placed = placed_settings(tokens, whole.into_iter().collect(), syn::parse2::<Setting>);
        Ok(placed.into_iter().fold(Self::default(), Self::kept))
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

/// The word the setting ahead starts with, when its value is a type.
fn type_setting_word(input: ParseStream<'_>) -> Option<TypeSettingWord> {
    ident_word(&input.fork().parse::<syn::Ident>().ok()?)
}

#[cfg(test)]
mod tests;
