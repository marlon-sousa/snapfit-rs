//! Adapter: how a field's type is written, as far as copies of it go.
//! Plays the role of its parent.

use super::{is_nameable, type_macro_in};
use crate::domain::TypeSpelling;

#[cfg(test)]
mod tests;

/// Whether `ty` holds an `impl Trait` or `_`, which no `let` or closure may
/// name, even beside a type macro, or else a type macro, which every copy
/// of it expands again.
pub(in crate::adapters::inbound) fn type_spelling(ty: &syn::Type) -> TypeSpelling {
    if !is_nameable(ty) {
        TypeSpelling::Unnameable
    } else if type_macro_in(ty).is_some() {
        TypeSpelling::ThroughMacro
    } else {
        TypeSpelling::Written
    }
}
