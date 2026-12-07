//! Adapter: the copy of a context's type a policy compares. Plays the role
//! of its parent.

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::ToTokens;

/// The type as a policy compares it: written again with every group a
/// `macro_rules!` puts around what it passes taken away, wherever it is,
/// and the outer reference's `'_` read as left out, the only `'_` a context
/// may hold. A type that does not read once its groups are gone, such as
/// `&dyn A + B` from `&$t`, is compared as written, its outer `'_` aside.
pub(super) fn compared(ty: &syn::Type) -> syn::Type {
    let read = syn::parse2(ungrouped(ty.to_token_stream())).unwrap_or_else(|_| ty.clone());
    match read {
        syn::Type::Reference(reference) => syn::Type::Reference(syn::TypeReference {
            lifetime: reference.lifetime.clone().filter(is_named),
            ..reference
        }),
        other => other,
    }
}

fn is_named(lifetime: &syn::Lifetime) -> bool {
    lifetime.ident != "_"
}

/// The tokens with each group of no delimiter replaced by what it holds.
fn ungrouped(tokens: TokenStream) -> TokenStream {
    tokens.into_iter().flat_map(ungrouped_tree).collect()
}

fn ungrouped_tree(tree: TokenTree) -> TokenStream {
    match tree {
        TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
            ungrouped(group.stream())
        }
        TokenTree::Group(group) => {
            let mut inner = Group::new(group.delimiter(), ungrouped(group.stream()));
            inner.set_span(group.span());
            TokenTree::Group(inner).into()
        }
        other => other.into(),
    }
}
