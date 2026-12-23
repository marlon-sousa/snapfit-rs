//! Adapter: which attributes the user wrote, snapfit's or their own. Plays
//! the role of its parent.

use std::str::FromStr;

use proc_macro2::TokenStream;
use strum::EnumString;

use super::words::{ident_word, is_word};
use crate::domain::DispatchAttributeKind;

pub(super) const CONTAINER: &str = "container";

/// The field attributes snapfit reads, and removes from the struct it writes.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
pub(crate) enum FieldAttribute {
    Singleton,
    Transient,
    /// `#[dispatch(...)]`, the syntax planned for static dispatch before
    /// `static_dispatch_for` replaced it, read only to be refused.
    Dispatch,
}

/// The word of `W` an attribute is written with, when its path is that one
/// word alone: `#[singleton]`, never `#[snapfit::singleton]`.
pub(crate) fn attribute_word<W: FromStr>(attr: &syn::Attribute) -> Option<W> {
    path_word(attr.path())
}

/// What an attribute has between its brackets, nothing when it has none.
pub(crate) fn attribute_arguments(attr: &syn::Attribute) -> TokenStream {
    attr.meta
        .require_list()
        .map(|list| list.tokens.clone())
        .unwrap_or_default()
}

/// The word of `W` a path is, when it is that one word alone.
fn path_word<W: FromStr>(path: &syn::Path) -> Option<W> {
    ident_word(path.get_ident()?)
}

pub(crate) fn is_snapfit_attribute(attr: &syn::Attribute) -> bool {
    attribute_word::<FieldAttribute>(attr).is_some()
}

/// An attribute snapfit writes back as the user wrote it.
pub(crate) fn is_user_attribute(attr: &&syn::Attribute) -> bool {
    !is_snapfit_attribute(attr) && !is_plain_container(attr) && !is_dispatch_attribute(attr)
}

/// `#[container]`, written as that one word.
pub(super) fn is_plain_container(attr: &syn::Attribute) -> bool {
    attr.path()
        .get_ident()
        .is_some_and(|ident| is_word(ident, CONTAINER))
}

/// `static_dispatch_for` or `extend_static_dispatch`, which `#[container]`
/// reads and removes from the struct it writes.
pub(crate) fn is_dispatch_attribute(attr: &syn::Attribute) -> bool {
    attribute_word::<DispatchAttributeKind>(attr).is_some()
}

/// An attribute named `static_dispatch` through any path, such as
/// `#[snapfit::static_dispatch]`, `#[di::static_dispatch]` or, imported,
/// `#[static_dispatch]`; one imported under another name cannot be told
/// from any other attribute.
pub(crate) fn is_static_dispatch_attribute(attr: &syn::Attribute) -> bool {
    attr.path()
        .segments
        .last()
        .is_some_and(|segment| is_word(&segment.ident, "static_dispatch"))
}
