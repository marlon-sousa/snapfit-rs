//! Adapter: which attributes of a struct are a `#[container]` of snapfit's,
//! by the path each is written through. Plays the role of its parent.

use proc_macro2::TokenStream;
use syn::ext::IdentExt;

use super::attributes::{CONTAINER, attribute_arguments, is_plain_container};
use super::crate_setting::readable_crate_path;

/// The paths that reach snapfit, as the `crate` of the macro's own arguments
/// and of any other `container` attribute of the struct give them, each as
/// its words.
pub(crate) struct ContainerPaths(Vec<Vec<String>>);

impl ContainerPaths {
    pub(crate) fn of(args: &TokenStream, attrs: &[syn::Attribute]) -> Self {
        let others = attrs
            .iter()
            .filter(is_named_container)
            .map(attribute_arguments);
        let given = std::iter::once(args.clone())
            .chain(others)
            .filter_map(|args| readable_crate_path(&args));
        Self(given.map(|path| words(&path)).collect())
    }

    /// Whether `attr` is another `#[container]`: written as that one word,
    /// `#[snapfit::container]`, or, for a `crate = di`, `#[di::container]`.
    /// One written through a path that no `crate` gives, or imported under
    /// another name, cannot be told from another crate's attribute.
    pub(crate) fn reach(&self, attr: &syn::Attribute) -> bool {
        is_plain_container(attr)
            || library(attr)
                .is_some_and(|library| library == ["snapfit"] || self.0.contains(&library))
    }
}

fn is_named_container(attr: &&syn::Attribute) -> bool {
    library(attr).is_some()
}

/// The words before `container` in the attribute's path, none when it is
/// another attribute.
fn library(attr: &syn::Attribute) -> Option<Vec<String>> {
    let mut words = words(attr.path());
    let name = words.pop()?;
    (name == CONTAINER).then_some(words)
}

fn words(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect()
}

#[cfg(test)]
mod tests;
