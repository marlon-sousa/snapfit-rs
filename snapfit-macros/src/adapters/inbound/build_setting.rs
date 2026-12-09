//! Adapter: reads `build = ...` on a field and `leaf_build = ...` in the
//! container's `field_defaults(...)`.

use derive_new::new;
use itertools::Itertools;
use quote::ToTokens;
use syn::ext::IdentExt;

use super::darling_models::{BuildMeta, BuildWord, FunctionNameMeta, single_word};
use crate::adapters::syntax::BuilderSyntax;
use crate::domain::{
    BuildProblem, BuilderMethods, Construction, Constructor, DependencyName, DomainError,
    FunctionName,
};

mod builder;
#[cfg(test)]
mod tests;

/// What a field's `build = ...` says, with the functions it names as the
/// user wrote them; all empty when the field writes no `build`.
#[derive(Debug, Default, PartialEq)]
pub(super) struct WrittenBuild {
    pub(super) construction: Option<Construction>,
    pub(super) constructor: Option<syn::Ident>,
    pub(super) builder: Option<BuilderSyntax>,
}

impl WrittenBuild {
    fn of(construction: Construction) -> Self {
        Self {
            construction: Some(construction),
            ..Self::default()
        }
    }

    fn named_constructor((name, ident): (FunctionName, syn::Ident)) -> Self {
        Self {
            constructor: Some(ident),
            ..Self::of(Construction::Constructor(Constructor::Named(name)))
        }
    }

    fn builder((methods, syntax): (BuilderMethods, BuilderSyntax)) -> Self {
        Self {
            builder: Some(syntax),
            ..Self::of(Construction::Builder(methods))
        }
    }
}

/// How a field's `build = ...` builds it.
pub(super) fn field_construction(
    dependency: &DependencyName,
    build: Option<BuildMeta>,
) -> Result<WrittenBuild, DomainError> {
    let name = dependency.clone();
    match build {
        None => Ok(WrittenBuild::default()),
        Some(BuildMeta::Word { word, written }) => mode(dependency, word, &written),
        Some(BuildMeta::UnknownWord(word)) => Err(BuildProblem::Unknown {
            dependency: name,
            written: word.to_string(),
        }
        .into()),
        Some(BuildMeta::Builder { word, settings }) => {
            builder::methods(dependency, &word, &settings).map(WrittenBuild::builder)
        }
        Some(BuildMeta::Constructor(function)) => {
            function_name(dependency, function).map(WrittenBuild::named_constructor)
        }
        Some(BuildMeta::Quoted(written)) => Err(BuildProblem::Quoted {
            dependency: name,
            written,
        }
        .into()),
        Some(BuildMeta::Invalid(written)) => Err(BuildProblem::NotABuild {
            dependency: name,
            written,
        }
        .into()),
        Some(BuildMeta::Bare) => Err(BuildProblem::Bare { dependency: name }.into()),
    }
}

/// `build = default`, `factory` or `builder`, whose default functions are
/// spelt at the word; `constructor` without its function's name is refused.
fn mode(
    dependency: &DependencyName,
    word: BuildWord,
    written: &syn::Ident,
) -> Result<WrittenBuild, DomainError> {
    match word {
        BuildWord::Default => Ok(WrittenBuild::of(Construction::Constructor(
            Constructor::Default,
        ))),
        BuildWord::Factory => Ok(WrittenBuild::of(Construction::Factory)),
        BuildWord::Builder => builder::methods(dependency, written, &[]).map(WrittenBuild::builder),
        BuildWord::Constructor => Err(BuildProblem::ConstructorWithoutName {
            dependency: dependency.clone(),
        }
        .into()),
    }
}

fn function_name(
    dependency: &DependencyName,
    value: FunctionNameMeta,
) -> Result<(FunctionName, syn::Ident), DomainError> {
    let dependency = dependency.clone();
    match value {
        FunctionNameMeta::Missing => {
            Err(BuildProblem::ConstructorWithoutName { dependency }.into())
        }
        FunctionNameMeta::Quoted(written) if written.trim().is_empty() => {
            Err(BuildProblem::ConstructorWithoutName { dependency }.into())
        }
        FunctionNameMeta::Bare(ident) => {
            FunctionName::new(ident.to_string()).map(|name| (name, ident))
        }
        FunctionNameMeta::Quoted(written) if syn::parse_str::<syn::Ident>(&written).is_ok() => {
            Err(BuildProblem::QuotedFunctionName {
                dependency,
                written,
            }
            .into())
        }
        FunctionNameMeta::Quoted(written) | FunctionNameMeta::Invalid(written) => {
            Err(BuildProblem::NotAFunctionName {
                dependency,
                written,
            }
            .into())
        }
    }
}

/// How `leaf_build = ...` builds a field with no `deps` and no `build` of its own.
#[derive(new, Debug, Default, PartialEq)]
pub(super) struct LeafBuild {
    pub(super) constructor: Constructor,
    /// The function of `leaf_build = constructor(...)` as the user wrote it.
    pub(super) ident: Option<syn::Ident>,
}

/// `leaf_build` in the container's `field_defaults(...)`: `default`, or
/// `constructor(...)`; leaving it out means `new`.
pub(super) fn leaf_build(setting: Option<BuildMeta>) -> Result<LeafBuild, DomainError> {
    match setting {
        None => Ok(LeafBuild::new(Constructor::New, None)),
        Some(BuildMeta::Word {
            word: BuildWord::Default,
            ..
        }) => Ok(LeafBuild::new(Constructor::Default, None)),
        Some(BuildMeta::Constructor(FunctionNameMeta::Bare(ident))) => {
            FunctionName::new(ident.to_string()).map(|name| named_leaf(name, ident))
        }
        Some(BuildMeta::Bare) => Err(BuildProblem::BareLeafBuild.into()),
        Some(other) => Err(BuildProblem::InvalidLeafBuild {
            written: written(&other),
        }
        .into()),
    }
}

fn named_leaf(name: FunctionName, ident: syn::Ident) -> LeafBuild {
    LeafBuild::new(Constructor::Named(name), Some(ident))
}

/// The value as the user wrote it, for a message that quotes it.
fn written(build: &BuildMeta) -> String {
    match build {
        BuildMeta::Word { written, .. } => written.unraw().to_string(),
        BuildMeta::UnknownWord(written) => written.to_string(),
        BuildMeta::Builder { settings, .. } => format!("builder({})", written_settings(settings)),
        BuildMeta::Constructor(function) => format!("constructor({})", written_function(function)),
        BuildMeta::Quoted(text) => format!("\"{text}\""),
        BuildMeta::Invalid(text) => text.clone(),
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

fn written_settings(settings: &[syn::Expr]) -> String {
    settings.iter().map(written_setting).join(", ")
}

/// A setting of `builder(...)` as written, its key, snapfit's word, without
/// the `r#` of a raw identifier.
fn written_setting(setting: &syn::Expr) -> String {
    match setting {
        syn::Expr::Assign(assign) => match single_word(&assign.left) {
            Some(key) => format!("{} = {}", key.unraw(), assign.right.to_token_stream()),
            None => setting.to_token_stream().to_string(),
        },
        _ => setting.to_token_stream().to_string(),
    }
}
