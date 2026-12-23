//! Adapter: the key of a context's type a policy compares. Plays the role
//! of its parent.

use super::super::type_key::type_key;
use crate::adapters::syntax::unwrapped;
use crate::domain::TypeKey;

/// The key of the type, its outer reference's `'_`, the only `'_` a context
/// may hold, read as left out, also when a macro or parentheses wrap that
/// reference.
pub(super) fn compared(ty: &syn::Type) -> TypeKey {
    match unwrapped(ty) {
        syn::Type::Reference(reference) => type_key(&syn::Type::Reference(syn::TypeReference {
            lifetime: reference.lifetime.clone().filter(is_named),
            ..reference.clone()
        })),
        other => type_key(other),
    }
}

fn is_named(lifetime: &syn::Lifetime) -> bool {
    lifetime.ident != "_"
}
