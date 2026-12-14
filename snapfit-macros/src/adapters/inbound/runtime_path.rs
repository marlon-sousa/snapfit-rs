//! Adapter: the path through which the generated code reaches snapfit's
//! runtime crate, `crate = <path>` or `::snapfit`.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::parse::{ParseStream, Parser};
use syn::{Token, parse_quote};

use super::darling_models::{Enclosable, RuntimeMeta};
use super::type_inspector::compact_type_tokens;
use crate::adapters::syntax::settings;
use crate::domain::{ArgumentProblem, AttributeProblem, DomainError, ShapeProblem};

/// `::snapfit`, when the attribute gives no `crate`.
pub(in crate::adapters) fn default_runtime_path() -> syn::Path {
    parse_quote!(::snapfit)
}

/// The path `crate = ...` gives, or the container's problem with what it
/// was given.
pub(super) fn runtime_path(
    meta: Option<Enclosable<RuntimeMeta>>,
) -> Result<syn::Path, DomainError> {
    let problem = match meta {
        None => return Ok(default_runtime_path()),
        Some(Enclosable::Value(RuntimeMeta::Path(path))) => return Ok(path),
        Some(Enclosable::Value(RuntimeMeta::Quoted(text))) => {
            ArgumentProblem::QuotedRuntimePath(text)
        }
        Some(Enclosable::Value(RuntimeMeta::Other(text))) => ArgumentProblem::NotARuntimePath(text),
        Some(Enclosable::Value(RuntimeMeta::Bare)) => ArgumentProblem::BareRuntimePath,
        Some(Enclosable::Enclosed { enclosure, inside }) => {
            ArgumentProblem::Shape(Box::new(ShapeProblem::RuntimePathEnclosed {
                enclosure,
                suggested: inside.and_then(path_inside),
            }))
        }
    };
    Err(AttributeProblem::Container { problem }.into())
}

/// The path brackets after `crate` hold, as written, to offer after `=`.
fn path_inside(inside: RuntimeMeta) -> Option<String> {
    match inside {
        RuntimeMeta::Path(path) => Some(compact_type_tokens(path.to_token_stream())),
        _ => None,
    }
}

/// The `crate` path among `args` that can be read, whatever else is wrong
/// with them, so that what a refused container still writes reaches snapfit.
pub(crate) fn readable_runtime_path(args: &TokenStream) -> syn::Path {
    settings(args)
        .iter()
        .find_map(crate_path)
        .unwrap_or_else(default_runtime_path)
}

/// The path of a `crate = <path>` setting.
pub(super) fn crate_path(setting: &TokenStream) -> Option<syn::Path> {
    crate_setting.parse2(setting.clone()).ok()
}

fn crate_setting(input: ParseStream) -> syn::Result<syn::Path> {
    input.parse::<Token![crate]>()?;
    input.parse::<Token![=]>()?;
    syn::Path::parse_mod_style(input)
}

#[cfg(test)]
mod tests;
