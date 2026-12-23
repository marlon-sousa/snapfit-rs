//! Adapter: the lint levels an item of the user's sets, which an item
//! snapfit writes from it keeps. Plays the role of its parent.

use strum::EnumString;
use syn::parse_quote;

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
/// marks, and a `cfg_attr` writing any of them under its own condition.
pub(crate) fn kept_allows(attrs: &[syn::Attribute]) -> Vec<syn::Meta> {
    attrs
        .iter()
        .filter_map(|attr| kept_allow(&attr.meta))
        .collect()
}

fn kept_allow(meta: &syn::Meta) -> Option<syn::Meta> {
    match ident_word(meta.path().get_ident()?)? {
        LintAttribute::Allow => Some(meta.clone()),
        LintAttribute::Expect => {
            let lints = &meta.require_list().ok()?.tokens;
            Some(parse_quote!(allow(#lints)))
        }
        LintAttribute::Deprecated => Some(parse_quote!(allow(deprecated))),
        LintAttribute::CfgAttr => {
            let (condition, written) = meta
                .require_list()
                .ok()?
                .parse_args_with(cfg_attr_arguments)
                .ok()?;
            let kept: Vec<_> = written.iter().filter_map(kept_allow).collect();
            if kept.is_empty() {
                return None;
            }
            Some(parse_quote!(cfg_attr(#condition, #(#kept),*)))
        }
    }
}
