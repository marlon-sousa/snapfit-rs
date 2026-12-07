//! Adapter: the value of each `context` setting of a field attribute, read
//! apart from the settings darling reads.

use syn::parse::ParseStream;

use super::type_entry::{TypeEntry, one_type};

/// One `context` setting's value, `context = <Type>` or the shape it was
/// written in instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct ContextMeta(pub(in crate::adapters::inbound) TypeEntry);

impl ContextMeta {
    /// The word every `context` setting is written with.
    pub(super) const WORD: &'static str = "context";

    /// The value after the `context` word: any type, for a policy to
    /// refuse one that generated code cannot name.
    pub(super) fn parse_value(input: ParseStream<'_>) -> syn::Result<Self> {
        one_type(input, is_any_type).map(Self)
    }
}

fn is_any_type(_: &syn::Type) -> bool {
    true
}
