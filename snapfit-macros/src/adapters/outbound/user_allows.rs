//! Adapter: the allows the user writes on the container or on a field, kept
//! by what snapfit writes from it, so that what the user quiets there stays
//! quiet and nothing else does.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse_quote;

use crate::adapters::syntax::{FieldSyntax, written_allows};

#[cfg(test)]
mod tests;

/// `items`, each under the allows among `attrs`, the container's own,
/// written before the item's. Tokens that are not items, and an item of a
/// kind `item_attributes` does not name, are returned as they are, without
/// the allows.
pub(super) fn under_container_allows(attrs: &[syn::Attribute], items: TokenStream) -> TokenStream {
    let allows = written_allows(attrs);
    if allows.is_empty() {
        return items;
    }
    let Ok(mut file) = syn::parse2::<syn::File>(items.clone()) else {
        return items;
    };
    file.items
        .iter_mut()
        .filter_map(item_attributes)
        .for_each(|attributes| prepend(attributes, &allows));
    file.into_token_stream()
}

fn prepend(attributes: &mut Vec<syn::Attribute>, allows: &[syn::Meta]) {
    let allows = allows.iter().map(outer_attribute);
    attributes.splice(..0, allows);
}

fn outer_attribute(allow: &syn::Meta) -> syn::Attribute {
    parse_quote!(#[#allow])
}

/// The attributes of an item of a kind snapfit writes; one it starts to
/// write is added here, or it loses the container's allows.
fn item_attributes(item: &mut syn::Item) -> Option<&mut Vec<syn::Attribute>> {
    match item {
        syn::Item::Const(item) => Some(&mut item.attrs),
        syn::Item::Enum(item) => Some(&mut item.attrs),
        syn::Item::Impl(item) => Some(&mut item.attrs),
        syn::Item::Struct(item) => Some(&mut item.attrs),
        syn::Item::Trait(item) => Some(&mut item.attrs),
        syn::Item::Type(item) => Some(&mut item.attrs),
        _ => None,
    }
}

/// The allows of a field, as attributes of what names a type it writes.
pub(super) fn user_allows(field: &FieldSyntax) -> TokenStream {
    attributes(&written_allows(&field.attrs))
}

/// Each of `allows` as an attribute.
pub(super) fn attributes<'a>(allows: impl IntoIterator<Item = &'a syn::Meta>) -> TokenStream {
    let allows = allows.into_iter();
    quote!(#(#[#allows])*)
}
