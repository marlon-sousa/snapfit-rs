//! Adapter: each setting's name without the `r#` of a raw identifier,
//! before darling, which compares names as text, reads them. Plays the role
//! of its parent.

use darling::ast::NestedMeta;
use syn::ext::IdentExt;

/// `setting`, its name without the `r#` of a raw identifier: `r#build` is
/// `build`.
pub(super) fn plain_named(setting: NestedMeta) -> NestedMeta {
    let NestedMeta::Meta(mut meta) = setting else {
        return setting;
    };
    let path = match &mut meta {
        syn::Meta::Path(path) => path,
        syn::Meta::List(list) => &mut list.path,
        syn::Meta::NameValue(assigned) => &mut assigned.path,
    };
    for segment in &mut path.segments {
        segment.ident = segment.ident.unraw();
    }
    NestedMeta::Meta(meta)
}

#[cfg(test)]
mod tests;
