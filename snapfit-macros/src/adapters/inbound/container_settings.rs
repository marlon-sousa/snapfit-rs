//! Adapter: reads the settings of `#[container(...)]`, each apart from the
//! others. Plays the role of its parent.

use derive_new::new;

use super::build_setting::{LeafBuild, leaf_build, written};
use super::darling_models::{BooleanMeta, BuildMeta, ContainerAttrMeta, ParentTypeMeta};
use super::field_defaults::{WrittenFieldDefaults, field_defaults};
use super::runtime_path::{default_runtime_path, runtime_path};
use crate::domain::{
    ArgumentProblem, AttributeProblem, BooleanProblem, Concurrency, DomainError, DomainErrors,
    Introspection, ParentSetting, Pipeline, TypeName,
};

/// What the settings of `#[container(...)]` say, each checked when it is
/// read. A container that writes no `crate` reaches snapfit through
/// `::snapfit`.
#[derive(new)]
pub(super) struct ContainerSettings {
    #[new(default)]
    pub(super) parent: Option<ParentSetting>,
    #[new(default)]
    pub(super) introspection: Introspection,
    #[new(default)]
    pub(super) field_defaults: WrittenFieldDefaults,
    #[new(default)]
    pub(super) concurrency: Concurrency,
    #[new(value = "default_runtime_path()")]
    pub(super) runtime: syn::Path,
}

/// The container's settings, or every problem they have. Each setting is
/// checked apart from the others: one rescued from an attribute that does not
/// read is checked alone.
pub(super) fn container_settings(
    meta: &ContainerAttrMeta,
) -> Result<ContainerSettings, DomainErrors> {
    Pipeline::new()
        .step(refuse_mode)
        .step(read_parent)
        .step(read_introspection)
        .step(refuse_leaf_build)
        .step(read_field_defaults)
        .step(read_concurrency)
        .step(read_runtime)
        .process(meta, ContainerSettings::new())
}

/// `mode`, whatever its value, removed in 0.5.0.
fn refuse_mode(meta: &ContainerAttrMeta, _: &mut ContainerSettings) -> Result<(), DomainErrors> {
    match meta.mode {
        Some(_) => Err(AttributeProblem::RemovedMode)?,
        None => Ok(()),
    }
}

fn read_parent(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.parent = meta.parent.as_ref().map(parent_of).transpose()?;
    Ok(())
}

fn read_introspection(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.introspection = if meta.introspection {
        Introspection::On
    } else {
        Introspection::Off
    };
    Ok(())
}

/// `leaf_build`, whatever its value, moved in 0.5.0 into `field_defaults`,
/// with what `field_defaults` would refuse of its value.
fn refuse_leaf_build(
    meta: &ContainerAttrMeta,
    _: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    let Some(leaf) = &meta.leaf_build else {
        return Ok(());
    };
    let value = match leaf {
        BuildMeta::Bare => Ok(LeafBuild::default()),
        written_leaf => leaf_build(Some(written_leaf.clone())),
    };
    let moved = AttributeProblem::MovedLeafBuild {
        written: moved_value(leaf),
    };
    DomainErrors::check(std::iter::once(moved.into()).chain(value.err()).collect())
}

/// The value `leaf_build` was written with, or `default` when it has none,
/// for the message to show in the new spelling.
fn moved_value(leaf: &BuildMeta) -> String {
    match leaf {
        BuildMeta::Bare => "default".to_string(),
        written_leaf => written(written_leaf),
    }
}

fn read_field_defaults(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.field_defaults = field_defaults(meta.field_defaults.as_ref())?;
    Ok(())
}

fn read_concurrency(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.concurrency = concurrency_of(meta.concurrent_build.as_ref())?;
    Ok(())
}

fn read_runtime(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.runtime = runtime_path(meta.runtime.clone())?;
    Ok(())
}

/// The attribute's problem `problem`, as an error of `#[container]`.
pub(super) fn container_problem(problem: ArgumentProblem) -> DomainError {
    AttributeProblem::Container { problem }.into()
}

/// The parent container's type, which the feature gate then refuses as planned.
fn parent_of(parent: &ParentTypeMeta) -> Result<ParentSetting, DomainError> {
    match parent {
        ParentTypeMeta::Named(name) => TypeName::new(name.clone()).map(ParentSetting::Named),
        ParentTypeMeta::Bare => Ok(ParentSetting::Bare),
    }
}

/// `concurrent_build = true` or `false`, or sequential when it is left out.
fn concurrency_of(written: Option<&BooleanMeta>) -> Result<Concurrency, DomainError> {
    let problem = match written {
        None | Some(BooleanMeta::False) => return Ok(Concurrency::Sequential),
        Some(BooleanMeta::True(_)) => return Ok(Concurrency::Concurrent),
        Some(BooleanMeta::Bare) => ArgumentProblem::Boolean(BooleanProblem::BareConcurrentBuild),
        Some(BooleanMeta::InParentheses) => {
            ArgumentProblem::Boolean(BooleanProblem::ConcurrentBuildInParentheses)
        }
        Some(BooleanMeta::NotABoolean(written)) => {
            ArgumentProblem::Boolean(BooleanProblem::NotAConcurrentBuildValue(written.clone()))
        }
    };
    Err(container_problem(problem))
}
