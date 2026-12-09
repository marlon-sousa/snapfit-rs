//! Adapter: reads the settings of `#[container(...)]`, each apart from the
//! others. Plays the role of its parent.

use derive_new::new;

use super::build_setting::{self, LeafBuild};
use super::darling_models::{BooleanMeta, ContainerAttrMeta, ParentTypeMeta};
use super::runtime_path::{default_runtime_path, runtime_path};
use crate::domain::{
    ArgumentProblem, AttributeProblem, Concurrency, DomainError, DomainErrors, Introspection,
    ParentSetting, Pipeline, TypeName,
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
    pub(super) leaf: LeafBuild,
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
        .step(read_leaf_build)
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

fn read_leaf_build(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.leaf = build_setting::leaf_build(meta.leaf_build.clone())?;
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
        Some(BooleanMeta::Bare) => ArgumentProblem::BareConcurrentBuild,
        Some(BooleanMeta::InParentheses) => ArgumentProblem::ConcurrentBuildInParentheses,
        Some(BooleanMeta::NotABoolean(written)) => {
            ArgumentProblem::NotAConcurrentBuildValue(written.clone())
        }
    };
    Err(container_problem(problem))
}
