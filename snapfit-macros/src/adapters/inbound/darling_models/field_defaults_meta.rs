//! Adapter: `field_defaults(...)` on `#[container]`, and each of the
//! settings it holds, as darling reads them.

use darling::FromMeta;

use super::{BooleanMeta, BuildMeta};

/// `field_defaults(...)`, with the settings between its parentheses, or the
/// shape it was written in instead, refused when it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum FieldDefaultsMeta {
    /// `field_defaults(...)`.
    List(syn::MetaList),
    /// `field_defaults` with no value.
    Bare,
    /// `field_defaults = <value>`.
    Assigned,
    /// `field_defaults[...]` or `field_defaults{...}`.
    NotInParentheses,
}

impl FromMeta for FieldDefaultsMeta {
    /// Every shape is read here, so that each is refused in snapfit's words,
    /// and the settings inside are read one by one, each at its place.
    fn from_meta(meta: &syn::Meta) -> darling::Result<Self> {
        Ok(match meta {
            syn::Meta::Path(_) => Self::Bare,
            syn::Meta::List(list) => match list.delimiter {
                syn::MacroDelimiter::Paren(_) => Self::List(list.clone()),
                syn::MacroDelimiter::Brace(_) | syn::MacroDelimiter::Bracket(_) => {
                    Self::NotInParentheses
                }
            },
            syn::Meta::NameValue(_) => Self::Assigned,
        })
    }
}

/// One setting of `field_defaults(...)`, read alone: each field is
/// `#[darling(default)]`, so a setting reads on its own.
#[derive(Debug, Default, Clone, PartialEq, Eq, FromMeta)]
pub(in crate::adapters::inbound) struct FieldDefaultSettingsMeta {
    #[darling(default)]
    pub(in crate::adapters::inbound) leaf_build: Option<BuildMeta>,
    #[darling(default, rename = "async")]
    pub(in crate::adapters::inbound) is_async: Option<BooleanMeta>,
    #[darling(default)]
    pub(in crate::adapters::inbound) fallible: Option<BooleanMeta>,
}
