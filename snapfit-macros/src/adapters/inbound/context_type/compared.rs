//! Adapter: the key of a context's type a policy compares. Plays the role
//! of its parent.

use quote::ToTokens;

use super::super::type_key::{plain_tokens, type_key};
use crate::domain::TypeKey;

/// The key of the type, written again with every group a `macro_rules!`
/// puts around what it passes taken away, wherever it is, and the outer
/// reference's `'_` read as left out, the only `'_` a context may hold. A
/// type that does not read once its groups are gone, such as `&dyn A + B`
/// from `&$t`, is keyed as written, its outer `'_` aside.
pub(super) fn compared(ty: &syn::Type) -> TypeKey {
    let read = syn::parse2(plain_tokens(ty.to_token_stream())).unwrap_or_else(|_| ty.clone());
    let read = match read {
        syn::Type::Reference(reference) => syn::Type::Reference(syn::TypeReference {
            lifetime: reference.lifetime.filter(is_named),
            ..reference
        }),
        other => other,
    };
    type_key(read.to_token_stream())
}

fn is_named(lifetime: &syn::Lifetime) -> bool {
    lifetime.ident != "_"
}
