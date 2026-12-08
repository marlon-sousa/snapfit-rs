//! Adapter: the settings of a field attribute in the order written, with
//! each setting whose value is a type taken out of them for the adapter to
//! read, since darling cannot read a type such as `Cache<Order>`.

use darling::ast::NestedMeta;
use proc_macro2::TokenStream;
use syn::parse::{Parse, ParseStream};

use super::context_meta::ContextMeta;
use super::error_meta::ErrorMeta;
use super::implementation_meta::{ImplementationKey, ImplementationMeta};
use super::unreadable_attribute::WrittenSetting;
use crate::adapters::syntax::settings;
use crate::domain::SettingPosition;

#[derive(Default)]
pub(super) struct FieldSettings {
    /// Every setting darling reads, each at its place among all of them.
    pub(super) settings: Vec<WrittenSetting>,
    pub(super) implementations: Vec<ImplementationMeta>,
    pub(super) contexts: Vec<ContextMeta>,
    pub(super) errors: Vec<ErrorMeta>,
}

enum Setting {
    Implementation(ImplementationMeta),
    Context(ContextMeta),
    Error(ErrorMeta),
    Other(NestedMeta),
}

impl FieldSettings {
    /// The settings between a field attribute's parentheses, split by the
    /// `settings` the outbound adapter counts places with.
    pub(super) fn read(tokens: &TokenStream) -> syn::Result<Self> {
        let pieces = settings(tokens).into_iter().map(syn::parse2::<Setting>);
        let written = pieces.collect::<syn::Result<Vec<_>>>()?;
        Ok(written
            .into_iter()
            .enumerate()
            .fold(Self::default(), Self::kept))
    }

    /// The settings with `setting` kept where it is read.
    fn kept(mut self, (index, setting): (usize, Setting)) -> Self {
        match setting {
            Setting::Implementation(meta) => self.implementations.push(meta),
            Setting::Context(meta) => self.contexts.push(meta),
            Setting::Error(meta) => self.errors.push(meta),
            Setting::Other(meta) => self
                .settings
                .push(WrittenSetting::new(SettingPosition::new(index), meta)),
        }
        self
    }
}

impl Parse for Setting {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let Ok(word) = input.fork().parse::<syn::Ident>() else {
            return input.parse().map(Self::Other);
        };
        let word = word.to_string();
        if let Ok(key) = word.parse::<ImplementationKey>() {
            input.parse::<syn::Ident>()?;
            return ImplementationMeta::parse_value(key, input).map(Self::Implementation);
        }
        if word == ContextMeta::WORD {
            input.parse::<syn::Ident>()?;
            return ContextMeta::parse_value(input).map(Self::Context);
        }
        if word == ErrorMeta::WORD {
            input.parse::<syn::Ident>()?;
            return ErrorMeta::parse_value(input).map(Self::Error);
        }
        input.parse().map(Self::Other)
    }
}
