//! Adapter: the lint levels an item of the user's sets, which an item
//! snapfit writes from it keeps. Plays the role of its parent.

use strum::EnumString;
use syn::spanned::Spanned;
use syn::{parse_quote, parse_quote_spanned};

use super::attributes::attribute_word;
use super::conditional::cfg_attr_arguments;
use super::words::ident_word;

#[cfg(test)]
mod tests;

/// The attributes that set, or can write what sets, a lint level a copy of
/// their item needs.
#[derive(EnumString, Debug, Clone, Copy, PartialEq, Eq)]
#[strum(serialize_all = "snake_case")]
enum LintAttribute {
    Allow,
    Expect,
    Deprecated,
    CfgAttr,
}

/// The `allow`s an item snapfit writes from the user's item keeps, so that
/// what the user's item quiets stays quiet in the copy: each `allow` as
/// written, each `expect` as an `allow`, since the copy may not trip it,
/// `deprecated` as `allow(deprecated)`, since the copy uses the item it
/// marks, spanned at `deprecated`, where a crate's `forbid(deprecated)`
/// refuses it, and a `cfg_attr` writing any of them under its own condition.
pub(crate) fn kept_allows(attrs: &[syn::Attribute]) -> Vec<syn::Meta> {
    kept(attrs, Kept::Every)
}

/// The `allow(deprecated)` an item snapfit writes from a deprecated item of
/// the user's needs, since it uses that item, and nothing else: a
/// `cfg_attr` writing `deprecated` keeps it under its own condition.
pub(crate) fn deprecation_allows(attrs: &[syn::Attribute]) -> Vec<syn::Meta> {
    kept(attrs, Kept::Deprecation)
}

/// The allows the user writes on a container or a field, for what snapfit
/// writes from it: each `allow` as written and each `expect` as an `allow`,
/// as `kept_allows` keeps them. A `deprecated` is left to
/// `deprecation_allows`, since being deprecated quiets nothing the user names.
pub(crate) fn written_allows(attrs: &[syn::Attribute]) -> Vec<syn::Meta> {
    kept(attrs, Kept::Written)
}

/// `#[deprecated]`, which a getter of a deprecated field carries whole, so
/// that what rustc says of it points at the user's own attribute. A field
/// under a `cfg_attr` is refused, so none writes it here.
pub(crate) fn is_deprecated(attr: &syn::Attribute) -> bool {
    attribute_word(attr) == Some(LintAttribute::Deprecated)
}

/// Which of the allows an item gives rise to are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kept {
    /// Those of its `allow`s, `expect`s and `deprecated`.
    Every,
    /// That of its `deprecated` alone.
    Deprecation,
    /// Those of its `allow`s and `expect`s alone.
    Written,
}

fn kept(attrs: &[syn::Attribute], which: Kept) -> Vec<syn::Meta> {
    attrs
        .iter()
        .filter_map(|attr| kept_allow(&attr.meta, which))
        .collect()
}

fn kept_allow(meta: &syn::Meta, which: Kept) -> Option<syn::Meta> {
    match ident_word(meta.path().get_ident()?)? {
        LintAttribute::Allow | LintAttribute::Expect if which == Kept::Deprecation => None,
        // One that is no list is not copied: rustc reports it on the struct,
        // and one on a transient, which the struct drops, is reported nowhere.
        LintAttribute::Allow => meta.require_list().is_ok().then(|| meta.clone()),
        LintAttribute::Expect => {
            let lints = &meta.require_list().ok()?.tokens;
            Some(parse_quote!(allow(#lints)))
        }
        LintAttribute::Deprecated if which == Kept::Written => None,
        LintAttribute::Deprecated => {
            let span = meta.path().span();
            Some(parse_quote_spanned!(span=> allow(deprecated)))
        }
        LintAttribute::CfgAttr => {
            let (condition, written) = meta
                .require_list()
                .ok()?
                .parse_args_with(cfg_attr_arguments)
                .ok()?;
            let kept: Vec<_> = written
                .iter()
                .filter_map(|meta| kept_allow(meta, which))
                .collect();
            if kept.is_empty() {
                return None;
            }
            Some(parse_quote!(cfg_attr(#condition, #(#kept),*)))
        }
    }
}
