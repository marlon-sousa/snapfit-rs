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
    unraw_segments(path);
    NestedMeta::Meta(meta)
}

/// `path`, each segment without the `r#` of a raw identifier.
pub(super) fn plain_path(mut path: syn::Path) -> syn::Path {
    unraw_segments(&mut path);
    path
}

fn unraw_segments(path: &mut syn::Path) {
    for segment in &mut path.segments {
        segment.ident = segment.ident.unraw();
    }
}

#[cfg(test)]
mod tests;
