//! Adapter: the settings of a field attribute in the order written, with
//! each setting whose value is a type taken out of them for the adapter to
//! read, since darling cannot read a type such as `Cache<Order>`.

use darling::ast::NestedMeta;
use proc_macro2::TokenStream;
use syn::Token;
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::context_meta::ContextMeta;
use super::error_meta::ErrorMeta;
use super::implementation_meta::{ImplementationKey, ImplementationMeta};
use super::unreadable_attribute::{Placed, WrittenSetting, placed_settings};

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
    /// The settings between a field attribute's parentheses, read whole as
    /// before, each at the place `placed_settings` gives it.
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

#[cfg(test)]
mod tests;
