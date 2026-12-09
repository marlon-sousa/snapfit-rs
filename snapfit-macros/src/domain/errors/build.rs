//! Error: why a field's build, or the container's leaf_build, cannot build
//! it, and why a field cannot follow a default of `field_defaults`.

use derive_more::Display;
use thiserror::Error;

use crate::domain::names::DependencyName;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum BuildProblem {
    #[error(
        "build = {written} on field '{dependency}' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor({written}) to call a function of that name"
    )]
    Unknown {
        dependency: DependencyName,
        written: String,
    },
    #[error(
        "build \"{written}\" on field '{dependency}' must be written without quotes: build = {written}"
    )]
    Quoted {
        dependency: DependencyName,
        written: String,
    },
    #[error(
        "build = {written} on field '{dependency}' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(connect)"
    )]
    NotABuild {
        dependency: DependencyName,
        written: String,
    },
    #[error(
        "build = constructor on field '{dependency}' needs the function's name, such as build = constructor(connect)"
    )]
    ConstructorWithoutName { dependency: DependencyName },
    #[error(
        "constructor \"{written}\" on field '{dependency}' must be written without quotes: build = constructor({written})"
    )]
    QuotedFunctionName {
        dependency: DependencyName,
        written: String,
    },
    #[error(
        "constructor '{written}' on field '{dependency}' must be a function name, such as build = constructor(connect)"
    )]
    NotAFunctionName {
        dependency: DependencyName,
        written: String,
    },
    #[error("the setting 'build' on field '{dependency}' needs a value, such as build = default")]
    Bare { dependency: DependencyName },
    #[error("the setting 'leaf_build' needs a value, such as leaf_build = default")]
    BareLeafBuild,
    #[error(
        "leaf_build = {written} cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open)"
    )]
    InvalidLeafBuild { written: String },
    #[error(
        "field '{dependency}' is built with build = default, which takes no dependencies; remove its deps, or build it another way"
    )]
    DefaultWithDependencies { dependency: DependencyName },
    #[error(
        "field '{dependency}' is built with build = default, which cannot fail; remove fallible = true, or build it another way"
    )]
    CannotFail { dependency: DependencyName },
    #[error(
        "field '{dependency}' is {need}{from}, and {build} cannot build {} field, because Default::default() {}; a field built by Default can say {need} = false, and {} field can be built by {}",
        .need.with_article(),
        .need.what_default_cannot_do(),
        .need.with_article(),
        .need.ways_out()
    )]
    CannotFollowDefault {
        dependency: DependencyName,
        need: BuildNeed,
        from: SettingSource,
        build: DefaultBuild,
    },
}

/// What a field needs of what builds it that `Default::default()` cannot give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum BuildNeed {
    /// `async = true`: what builds it is awaited.
    #[display("async")]
    Awaited,
    /// `fallible = true`: what builds it returns a `Result`.
    #[display("fallible")]
    Fallible,
}

impl BuildNeed {
    fn with_article(self) -> &'static str {
        match self {
            Self::Awaited => "an async",
            Self::Fallible => "a fallible",
        }
    }

    fn what_default_cannot_do(self) -> &'static str {
        match self {
            Self::Awaited => "cannot be awaited",
            Self::Fallible => "cannot fail",
        }
    }

    fn ways_out(self) -> &'static str {
        match self {
            Self::Awaited => "a constructor, a factory or a builder that is awaited",
            Self::Fallible => "a constructor, a factory or a builder that returns a Result",
        }
    }
}

/// Who says that a field is async or fallible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum SettingSource {
    /// The field's own setting.
    #[display("")]
    Field,
    /// The container's `field_defaults`, for a field that does not say.
    #[display(", from the container's field_defaults")]
    FieldDefaults,
}

/// What would build a field by `Default::default()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
pub(crate) enum DefaultBuild {
    /// The field's own `build = default`.
    #[display("build = default")]
    Own,
    /// The container's `field_defaults(leaf_build = default)`, for a leaf.
    #[display("the container's leaf_build = default")]
    Leaf,
}

impl BuildProblem {
    pub(crate) fn subject(&self) -> Option<&DependencyName> {
        match self {
            Self::Unknown { dependency, .. }
            | Self::Quoted { dependency, .. }
            | Self::NotABuild { dependency, .. }
            | Self::ConstructorWithoutName { dependency }
            | Self::QuotedFunctionName { dependency, .. }
            | Self::NotAFunctionName { dependency, .. }
            | Self::DefaultWithDependencies { dependency }
            | Self::Bare { dependency }
            | Self::CannotFail { dependency }
            | Self::CannotFollowDefault { dependency, .. } => Some(dependency),
            Self::InvalidLeafBuild { .. } | Self::BareLeafBuild => None,
        }
    }
}
