//! Adapter: the value of each `error` setting of a field attribute, read
//! apart from the settings darling reads.

use quote::quote;
use syn::parse::ParseStream;

use super::super::type_inspector::{is_nameable, names_self};
use super::type_entry::{TypeEntry, one_type};

/// One `error` setting's value, `error = <Type>` or the shape it was
/// written in instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct ErrorMeta(pub(in crate::adapters::inbound) TypeEntry);

impl ErrorMeta {
    /// The word every `error` setting is written with.
    pub(super) const WORD: &'static str = "error";

    /// The value after the `error` word: a type generated code can name
    /// the same way in the container and in the enum it generates.
    pub(super) fn parse_value(input: ParseStream<'_>) -> syn::Result<Self> {
        one_type(input, is_error_type).map(Self)
    }
}

/// No `impl Trait`, `_` or `Self` anywhere in it: `Self` would mean the
/// container in the getter but the enum in the enum's own impls.
fn is_error_type(ty: &syn::Type) -> bool {
    is_nameable(ty) && !names_self(quote!(#ty))
}
