//! Adapter: a build as the user wrote it, for a message that quotes it,
//! with snapfit's own words named without the `r#` of a raw identifier.
//! Plays the role of its parent.

use itertools::Itertools;
use quote::ToTokens;
use syn::ext::IdentExt;

use super::super::darling_models::{BuildMeta, BuilderKey, FunctionNameMeta, single_word};
use super::super::type_inspector::quoted_expr;
use crate::adapters::syntax::ident_word;

/// The value as the user wrote it, its build word plain.
pub(super) fn written(build: &BuildMeta) -> String {
    match build {
        BuildMeta::Word { written, .. } => written.unraw().to_string(),
        BuildMeta::UnknownWord(written) => written.to_string(),
        BuildMeta::Builder { settings, .. } => format!("builder({})", written_settings(settings)),
        BuildMeta::Constructor(function) => format!("constructor({})", written_function(function)),
        BuildMeta::Braced { word, value, .. } => format!("{word}{{{value}}}"),
        BuildMeta::Quoted(text) => format!("\"{text}\""),
        BuildMeta::Invalid(text) => text.clone(),
        BuildMeta::Enclosed { inside, .. } => inside.as_deref().map(written).unwrap_or_default(),
        BuildMeta::Bare => String::new(),
    }
}

fn written_function(function: &FunctionNameMeta) -> String {
    match function {
        FunctionNameMeta::Missing => String::new(),
        FunctionNameMeta::Bare(ident) => ident.to_token_stream().to_string(),
        FunctionNameMeta::Quoted(text) => format!("\"{text}\""),
        FunctionNameMeta::Invalid(text) => text.clone(),
    }
}

/// The settings of `builder(...)` as written, each key `builder` takes plain.
pub(super) fn written_settings(settings: &[syn::Expr]) -> String {
    settings.iter().map(written_setting).join(", ")
}

fn written_setting(setting: &syn::Expr) -> String {
    match setting {
        syn::Expr::Assign(assign) => format!(
            "{} = {}",
            written_key(&assign.left),
            quoted_expr(&assign.right)
        ),
        other => quoted_expr(other),
    }
}

/// A key as written, without the `r#` when it is one `builder` takes.
fn written_key(key: &syn::Expr) -> String {
    match single_word(key) {
        Some(word) if ident_word::<BuilderKey>(word).is_some() => word.unraw().to_string(),
        _ => quoted_expr(key),
    }
}
