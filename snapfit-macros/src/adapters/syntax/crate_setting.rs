//! Adapter: the path a `crate = <path>` setting gives, which says how the
//! user reaches snapfit. Plays the role of its parent.

use proc_macro2::TokenStream;
use syn::Token;
use syn::parse::{ParseStream, Parser};

use super::settings::settings;

/// The first `crate` path among `args` that can be read, whatever else is
/// wrong with them.
pub(crate) fn readable_crate_path(args: &TokenStream) -> Option<syn::Path> {
    settings(args).iter().find_map(crate_path)
}

/// The path of a `crate = <path>` setting.
fn crate_path(setting: &TokenStream) -> Option<syn::Path> {
    crate_setting.parse2(setting.clone()).ok()
}

fn crate_setting(input: ParseStream) -> syn::Result<syn::Path> {
    input.parse::<Token![crate]>()?;
    input.parse::<Token![=]>()?;
    syn::Path::parse_mod_style(input)
}

#[cfg(test)]
mod tests;
