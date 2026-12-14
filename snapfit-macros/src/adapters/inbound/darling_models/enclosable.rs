//! Adapter: a setting that takes its value after `=`, which darling refuses
//! in its own words when brackets follow the setting's word instead, read
//! with those brackets for the adapter to refuse in snapfit's.

use darling::FromMeta;

use crate::adapters::inbound::brackets::enclosure;
use crate::domain::Enclosure;

/// The setting's value, or the brackets written after its word instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum Enclosable<T> {
    Value(T),
    /// `<setting>(...)`, `<setting>[...]` or `<setting>{...}`, with what
    /// the brackets hold read as the value, when they hold one it reads.
    Enclosed {
        enclosure: Enclosure,
        inside: Option<T>,
    },
}

impl<T: FromMeta> FromMeta for Enclosable<T> {
    fn from_meta(meta: &syn::Meta) -> darling::Result<Self> {
        match meta {
            syn::Meta::List(list) => Ok(Self::Enclosed {
                enclosure: enclosure(&list.delimiter),
                inside: value_inside(list),
            }),
            other => T::from_meta(other).map(Self::Value),
        }
    }
}

/// What the list's brackets hold, read as the value after `=` would be,
/// when they hold one expression it reads.
pub(super) fn value_inside<T: FromMeta>(list: &syn::MetaList) -> Option<T> {
    let value = syn::parse2::<syn::Expr>(list.tokens.clone()).ok()?;
    T::from_expr(&value).ok()
}

#[cfg(test)]
mod tests;
