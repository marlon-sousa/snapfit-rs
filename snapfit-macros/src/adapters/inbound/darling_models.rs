//! Adapter: the attribute arguments as darling reads them, before they are checked.

use darling::FromMeta;
use proc_macro2::TokenStream;

use super::type_inspector::settings_to_write;
use crate::adapters::inbound::brackets::list_in_parentheses;
use crate::domain::{ArgumentProblem, Lifecycle};

mod boolean_meta;
mod build_meta;
mod context_meta;
mod enclosable;
mod error_meta;
mod expressions;
mod field_defaults_meta;
mod field_settings;
mod implementation_meta;
mod introspection_meta;
mod macro_groups;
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
mod written;

pub(super) use boolean_meta::BooleanMeta;
pub(super) use build_meta::{BuildMeta, BuildWord, BuilderKey, BuilderSettings, FunctionNameMeta};
pub(super) use context_meta::ContextMeta;
pub(super) use enclosable::Enclosable;
pub(super) use error_meta::ErrorMeta;
pub(super) use expressions::single_word;
pub(super) use field_defaults_meta::{FieldDefaultSettingsMeta, FieldDefaultsMeta};
use field_settings::FieldSettings;
pub(super) use implementation_meta::{ImplementationKey, ImplementationMeta, ImplementationValue};
pub(super) use introspection_meta::IntrospectionMeta;
pub(super) use one_by_one::{OneByOne, read_one_by_one};
pub(super) use parent_meta::ParentTypeMeta;
pub(super) use prerequisites::{PrerequisiteEntry, PrerequisiteList, PrerequisiteMeta};
pub(super) use repeats::{Repeats, without_repeats};
pub(super) use runtime_meta::RuntimeMeta;
pub(super) use type_entry::{EnclosedEntry, TypeEntry};
pub(super) use unreadable_attribute::{
    Place, Placed, ReadAttribute, UnreadableAttribute, WrittenSetting, read_alone,
};
use unreadable_attribute::{read_list, read_nested, unreadable, with_refusals};
pub(super) use written::{Written, written_settings};

#[derive(Debug, Default, Clone, PartialEq, Eq, FromMeta)]
pub(super) struct ContainerAttrMeta {
    #[darling(default)]
    pub(super) parent: Option<Enclosable<ParentTypeMeta>>,
    #[darling(default)]
    pub(super) introspection: Option<Enclosable<IntrospectionMeta>>,
    #[darling(default)]
    pub(super) concurrent_build: Option<BooleanMeta>,
    #[darling(default)]
    pub(super) field_defaults: Option<FieldDefaultsMeta>,
    #[darling(default, rename = "crate")]
    pub(super) runtime: Option<Enclosable<RuntimeMeta>>,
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
                    value: settings_to_write(&list.tokens),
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
            refused,
            shapes,
        } = FieldSettings::read(&tokens)
            .map_err(unreadable)
            .map_err(UnreadableAttribute::whole)?;
        let typed = Self {
            implementations,
            contexts,
            errors,
            ..Self::default()
        };
        let alone = settings
            .iter()
            .filter_map(read_alone)
            .chain(typed_settings(&typed))
            .collect();
        let read = match read_nested::<Self>(&settings, &shapes) {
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
                unreadable.settings.extend(typed_settings(&typed));
                Err(unreadable)
            }
        };
        with_refusals(read, refused, alone)
    }
}

/// The settings whose value is a type, as one value at the attribute, when
/// the field writes any.
fn typed_settings(typed: &DependencyAttrMeta) -> Option<Placed<DependencyAttrMeta>> {
    (*typed != DependencyAttrMeta::default()).then(|| Placed::new(Place::Attribute, typed.clone()))
}
