//! Adapter: which attributes the user wrote, snapfit's or their own. Plays
//! the role of its parent.

/// The field attributes snapfit reads, and removes from the struct it writes.
pub(crate) fn is_snapfit_attribute(attr: &syn::Attribute) -> bool {
    ["singleton", "transient", "dispatch"]
        .iter()
        .any(|name| attr.path().is_ident(name))
}

/// An attribute snapfit writes back as the user wrote it.
pub(crate) fn is_user_attribute(attr: &&syn::Attribute) -> bool {
    !is_snapfit_attribute(attr) && !is_container_attribute(attr) && !is_dispatch_attribute(attr)
}

/// `static_dispatch_for` or `extend_static_dispatch`, which `#[container]`
/// reads and removes from the struct it writes.
pub(crate) fn is_dispatch_attribute(attr: &syn::Attribute) -> bool {
    ["static_dispatch_for", "extend_static_dispatch"]
        .iter()
        .any(|name| attr.path().is_ident(name))
}

/// An attribute named `static_dispatch` through any path, such as
/// `#[snapfit::static_dispatch]`, `#[di::static_dispatch]` or, imported,
/// `#[static_dispatch]`; one imported under another name cannot be told
/// from any other attribute.
pub(crate) fn is_static_dispatch_attribute(attr: &syn::Attribute) -> bool {
    attr.path()
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "static_dispatch")
}

/// `#[container]`, with or without settings.
pub(crate) fn is_container_attribute(attr: &syn::Attribute) -> bool {
    attr.path().is_ident("container")
}
