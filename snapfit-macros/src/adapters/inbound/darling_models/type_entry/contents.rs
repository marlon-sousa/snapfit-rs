//! Adapter: what brackets right after the word of a setting that takes
//! types hold, read as the setting reads its one value after `=`. Plays
//! the role of its parent.

use proc_macro2::TokenStream;
use syn::parse::{ParseStream, Parser};

use super::{Accepts, TypeEntry, entry_value};
use crate::adapters::inbound::brackets::is_an_array;
use crate::domain::{EnclosedType, SuggestedType};

/// A setting's word followed by brackets, with what they hold read as
/// its value after `=` would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct EnclosedEntry {
    /// The brackets and what they hold, as written, with the type to
    /// write after `=` instead.
    pub(in crate::adapters::inbound) written: EnclosedType,
    /// What they hold, read as the one value after `=`, when they hold
    /// one, such as `Config`, `[u8; 4]` or `dyn Reader`.
    pub(in crate::adapters::inbound) alone: Option<Box<TypeEntry>>,
}

impl EnclosedEntry {
    pub(super) fn read(written: EnclosedType, tokens: &TokenStream, accepts: Accepts) -> Self {
        let alone = match tokens.is_empty() || is_an_array(tokens) {
            true => None,
            false => one_value(tokens, &written.suggested, accepts),
        };
        Self {
            written,
            alone: alone.map(Box::new),
        }
    }

    /// The entry with nothing read from its brackets, such as for a
    /// setting whose value after `=` would read them otherwise.
    pub(in crate::adapters::inbound) fn unread(self) -> Self {
        Self {
            alone: None,
            ..self
        }
    }
}

/// What `tokens` hold as one value after `=`: none for several types, and
/// only a type for an array, which must be the one they hold.
fn one_value(
    tokens: &TokenStream,
    suggested: &SuggestedType,
    accepts: Accepts,
) -> Option<TypeEntry> {
    match suggested {
        SuggestedType::Several(_) => None,
        SuggestedType::Array(_) => alone(tokens, accepts).filter(TypeEntry::is_type),
        SuggestedType::One(_) | SuggestedType::NoType => alone(tokens, accepts),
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
