//! Adapter: the settings of a field attribute in the order written, with
//! each setting whose value is a type taken out of them for the adapter to
//! read, since darling cannot read a type such as `Cache<Order>`.

use darling::ast::NestedMeta;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;

use super::context_meta::ContextMeta;
use super::implementation_meta::{ImplementationKey, ImplementationMeta};

pub(super) struct FieldSettings {
    /// Every setting darling reads.
    pub(super) settings: Vec<NestedMeta>,
    pub(super) implementations: Vec<ImplementationMeta>,
    pub(super) contexts: Vec<ContextMeta>,
}

enum Setting {
    Implementation(ImplementationMeta),
    Context(ContextMeta),
    Other(NestedMeta),
}

impl Parse for FieldSettings {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let written = Punctuated::<Setting, syn::Token![,]>::parse_terminated(input)?;
        let mut settings = Self {
            settings: Vec::new(),
            implementations: Vec::new(),
            contexts: Vec::new(),
        };
        for setting in written {
            settings.keep(setting);
        }
        Ok(settings)
    }
}

impl FieldSettings {
    fn keep(&mut self, setting: Setting) {
        match setting {
            Setting::Implementation(meta) => self.implementations.push(meta),
            Setting::Context(meta) => self.contexts.push(meta),
            Setting::Other(meta) => self.settings.push(meta),
        }
    }
}

impl Parse for Setting {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let Ok(word) = input.fork().parse::<syn::Ident>() else {
            return input.parse().map(Self::Other);
        };
        let word = word.to_string();
        if let Some(key) = ImplementationKey::of(&word) {
            input.parse::<syn::Ident>()?;
            return ImplementationMeta::parse_value(key, input).map(Self::Implementation);
        }
        if word == ContextMeta::WORD {
            input.parse::<syn::Ident>()?;
            return ContextMeta::parse_value(input).map(Self::Context);
        }
        input.parse().map(Self::Other)
    }
}
