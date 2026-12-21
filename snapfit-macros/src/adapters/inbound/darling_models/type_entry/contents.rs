//! Adapter: what brackets right after the word of a setting that takes
//! types hold, read as the setting reads its value after `=`. Plays the
//! role of its parent.

use proc_macro2::TokenStream;
use syn::parse::{ParseStream, Parser};

use super::{Accepts, TypeEntry, entry_value};
use crate::domain::{EnclosedType, SuggestedType};

/// A setting's word followed by brackets, with what they hold read as
/// its value after `=` would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct EnclosedEntry {
    /// The brackets and what they hold, as written, with the type to
    /// write after `=` instead.
    pub(in crate::adapters::inbound) written: EnclosedType,
    /// What they hold, read as the one value after `=`, when it reads as
    /// one, such as `Config`, `[u8; 4]` or `dyn Reader`, but not
    /// `Config, Clock` or an array's contents, such as `u8; 4`.
    pub(in crate::adapters::inbound) alone: Option<Box<TypeEntry>>,
    /// What they hold, read as the entries of a list in square brackets
    /// after `=`, unless they hold nothing or an array's contents.
    pub(in crate::adapters::inbound) listed: Option<Vec<TypeEntry>>,
}

impl EnclosedEntry {
    pub(super) fn read(written: EnclosedType, tokens: &TokenStream, accepts: Accepts) -> Self {
        if tokens.is_empty() {
            return Self {
                written,
                alone: None,
                listed: None,
            };
        }
        let (alone, listed) = match &written.suggested {
            SuggestedType::Several(_) => (None, listed(tokens, accepts)),
            SuggestedType::Array(_) => (alone(tokens, accepts).filter(TypeEntry::is_type), None),
            SuggestedType::One(_) | SuggestedType::NoType => {
                (alone(tokens, accepts), listed(tokens, accepts))
            }
        };
        Self {
            written,
            alone: alone.map(Box::new),
            listed,
        }
    }
}

/// `tokens` read as one value after `=`, also before a trailing comma.
fn alone(tokens: &TokenStream, accepts: Accepts) -> Option<TypeEntry> {
    let value = |input: ParseStream<'_>| value_before_a_comma(input, accepts);
    value.parse2(tokens.clone()).ok()
}

fn value_before_a_comma(input: ParseStream<'_>, accepts: Accepts) -> syn::Result<TypeEntry> {
    let value = entry_value(input, accepts)?;
    input.parse::<Option<syn::Token![,]>>()?;
    Ok(value)
}

/// `tokens` read as the entries between commas of a list after `=`.
fn listed(tokens: &TokenStream, accepts: Accepts) -> Option<Vec<TypeEntry>> {
    let entries = |input: ParseStream<'_>| {
        std::iter::from_fn(|| next_entry(input, accepts)).collect::<syn::Result<Vec<_>>>()
    };
    entries.parse2(tokens.clone()).ok()
}

/// The next entry of a list and the comma after it, or none at its end.
fn next_entry(input: ParseStream<'_>, accepts: Accepts) -> Option<syn::Result<TypeEntry>> {
    (!input.is_empty()).then(|| value_before_a_comma(input, accepts))
}
