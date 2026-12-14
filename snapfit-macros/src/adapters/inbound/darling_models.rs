//! Adapter: the attribute arguments as darling reads them, before they are checked.

use darling::FromMeta;
use proc_macro2::TokenStream;

use super::type_inspector::compact_type_tokens;
use crate::adapters::inbound::brackets::list_in_parentheses;
use crate::domain::{ArgumentProblem, Lifecycle};

mod boolean_meta;
mod build_meta;
mod context_meta;
mod error_meta;
mod expressions;
mod field_defaults_meta;
mod field_settings;
mod implementation_meta;
mod one_by_one;
mod parent_meta;
mod placed;
mod plain_names;
mod prerequisites;
mod repeats;
mod runtime_meta;
#[cfg(test)]
mod tests;
mod type_entry;
mod unreadable_attribute;

pub(super) use boolean_meta::BooleanMeta;
pub(super) use build_meta::{BuildMeta, BuildWord, FunctionNameMeta};
pub(super) use context_meta::ContextMeta;
pub(super) use error_meta::ErrorMeta;
pub(super) use expressions::single_word;
pub(super) use field_defaults_meta::{FieldDefaultSettingsMeta, FieldDefaultsMeta};
use field_settings::FieldSettings;
pub(super) use implementation_meta::{ImplementationKey, ImplementationMeta, ImplementationValue};
pub(super) use one_by_one::{OneByOne, read_one_by_one};
pub(super) use parent_meta::ParentTypeMeta;
pub(super) use prerequisites::{PrerequisiteEntry, PrerequisiteList, PrerequisiteMeta};
pub(super) use repeats::{Repeats, without_repeats};
pub(super) use runtime_meta::RuntimeMeta;
pub(super) use type_entry::TypeEntry;
pub(super) use unreadable_attribute::{
    Place, Placed, ReadAttribute, UnreadableAttribute, WrittenSetting, read_alone, written_settings,
};
use unreadable_attribute::{read_list, read_nested, unreadable};

#[derive(Debug, Default, Clone, PartialEq, Eq, FromMeta)]
pub(super) struct ContainerAttrMeta {
    #[darling(default)]
    pub(super) parent: Option<ParentTypeMeta>,
    #[darling(default)]
    pub(super) introspection: bool,
    #[darling(default)]
    pub(super) concurrent_build: Option<BooleanMeta>,
    #[darling(default)]
    pub(super) field_defaults: Option<FieldDefaultsMeta>,
    #[darling(default, rename = "crate")]
    pub(super) runtime: Option<RuntimeMeta>,
}

impl ContainerAttrMeta {
    pub(super) fn from_tokens(
        tokens: TokenStream,
    ) -> Result<ReadAttribute<Self>, UnreadableAttribute<Self>> {
        read_list(tokens)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, FromMeta)]
pub(super) struct DependencyAttrMeta {
    #[darling(default)]
    pub(super) deps: PrerequisiteList,
    #[darling(default, rename = "async")]
    pub(super) is_async: Option<BooleanMeta>,
    #[darling(default)]
    pub(super) build: Option<BuildMeta>,
    #[darling(default)]
    pub(super) fallible: Option<BooleanMeta>,
    /// Filled by `FieldSettings`, never by darling.
    #[darling(skip)]
    pub(super) implementations: Vec<ImplementationMeta>,
    /// Never filled: `FieldSettings` takes every `implementation` out
    /// first. Without it, darling's help for a misspelt setting would leave
    /// `implementation` out of the settings it offers.
    #[darling(default, rename = "implementation")]
    implementation_name: Option<darling::util::Ignored>,
    /// Never filled, as `implementation_name`.
    #[darling(default, rename = "implementations")]
    implementations_name: Option<darling::util::Ignored>,
    /// Filled by `FieldSettings`, never by darling.
    #[darling(skip)]
    pub(super) contexts: Vec<ContextMeta>,
    /// Never filled, as `implementation_name`.
    #[darling(default, rename = "context")]
    context_name: Option<darling::util::Ignored>,
    /// Filled by `FieldSettings`, never by darling.
    #[darling(skip)]
    pub(super) errors: Vec<ErrorMeta>,
    /// Never filled, as `implementation_name`.
    #[darling(default, rename = "error")]
    error_name: Option<darling::util::Ignored>,
}

impl DependencyAttrMeta {
    pub(super) fn from_attribute(
        lifecycle: Lifecycle,
        attr: &syn::Attribute,
    ) -> Result<ReadAttribute<Self>, UnreadableAttribute<Self>> {
        match &attr.meta {
            syn::Meta::Path(_) => Ok(ReadAttribute::new(Self::default())),
            syn::Meta::List(list) => match list_in_parentheses(list) {
                Ok(tokens) => Self::from_tokens(tokens.clone()),
                Err(brackets) => Err(UnreadableAttribute::whole(ArgumentProblem::InBrackets {
                    lifecycle,
                    brackets,
                    value: compact_type_tokens(list.tokens.clone()),
                })),
            },
            syn::Meta::NameValue(_) => Err(UnreadableAttribute::whole(ArgumentProblem::Assigned)),
        }
    }

    /// When darling refuses the rest, every `implementation`, `context` and
    /// `error` follow the rescued settings as one value, so that a repeated
    /// one is still refused.
    fn from_tokens(tokens: TokenStream) -> Result<ReadAttribute<Self>, UnreadableAttribute<Self>> {
        let FieldSettings {
            settings,
            implementations,
            contexts,
            errors,
        } = FieldSettings::read(&tokens)
            .map_err(unreadable)
            .map_err(UnreadableAttribute::whole)?;
        let typed = Self {
            implementations,
            contexts,
            errors,
            ..Self::default()
        };
        match read_nested::<Self>(&settings) {
            Ok(read) => Ok(ReadAttribute {
                settings: Self {
                    implementations: typed.implementations,
                    contexts: typed.contexts,
                    errors: typed.errors,
                    ..read.settings
                },
                ..read
            }),
            Err(mut unreadable) => {
                if typed != Self::default() {
                    unreadable
                        .settings
                        .push(Placed::new(Place::Attribute, typed));
                }
                Err(unreadable)
            }
        }
    }
}
