//! Error: why a field's build, or the leaf_build of the container's
//! field_defaults, cannot build it, and why a field cannot follow a default
//! of `field_defaults`.

use derive_more::Display;
use thiserror::Error;

use super::{BuildSetting, Enclosure};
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
    /// `build(...)`, `build[...]` or `build{...}`, with the build its
    /// brackets hold, when they hold one, as written.
    #[error(
        "build on field '{dependency}' takes its value after '=', not in {enclosure}; write {}",
        written_build(.suggested.as_deref())
    )]
    Enclosed {
        dependency: DependencyName,
        enclosure: Enclosure,
        suggested: Option<String>,
    },
    #[error("the setting 'leaf_build' needs a value, such as leaf_build = default")]
    BareLeafBuild,
    #[error(
        "leaf_build = {written} cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open)"
    )]
    InvalidLeafBuild { written: String },
    /// `leaf_build(...)`, `leaf_build[...]` or `leaf_build{...}`, with the
    /// leaf build its brackets hold, when they hold one, as written.
    #[error(
        "leaf_build takes its value after '=', not in {enclosure}; write {}",
        written_leaf_build(.suggested.as_deref())
    )]
    LeafBuildEnclosed {
        enclosure: Enclosure,
        suggested: Option<String>,
    },
    #[error(
        "field '{dependency}' is built with build = default, which takes no dependencies; remove its deps, or build it another way"
    )]
    DefaultWithDependencies { dependency: DependencyName },
    #[error(
        "field '{dependency}' is async{from}, and {build} cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    )]
    DefaultCannotAwait {
        dependency: DependencyName,
        from: SettingSource,
        build: DefaultBuild,
    },
    #[error(
        "field '{dependency}' is fallible{from}, and {build} cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result"
    )]
    DefaultCannotFail {
        dependency: DependencyName,
        from: SettingSource,
        build: DefaultBuild,
    },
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
            | Self::Enclosed { dependency, .. }
            | Self::DefaultCannotAwait { dependency, .. }
            | Self::DefaultCannotFail { dependency, .. } => Some(dependency),
            Self::InvalidLeafBuild { .. }
            | Self::BareLeafBuild
            | Self::LeafBuildEnclosed { .. } => None,
        }
    }
}

/// `build = ` with the build written, or every way to build a field.
fn written_build(suggested: Option<&str>) -> String {
    match suggested {
        Some(build) => format!("build = {build}"),
        None => BuildSetting::Build.every_way().to_owned(),
    }
}

/// `leaf_build = ` with the leaf build written, or every way to build a leaf.
fn written_leaf_build(suggested: Option<&str>) -> String {
    match suggested {
        Some(build) => format!("leaf_build = {build}"),
        None => BuildSetting::LeafBuild.every_way().to_owned(),
    }
}
