//! Adapter: reads the settings of `#[container(...)]`, each apart from the
//! others. Plays the role of its parent.

use derive_new::new;

use super::build_setting::{self, LeafBuild};
use super::darling_models::{ContainerAttrMeta, ParentTypeMeta};
use super::runtime_path::{default_runtime_path, runtime_path};
use crate::domain::{
    ArgumentProblem, AttributeProblem, DomainError, DomainErrors, Execution, Introspection,
    Pipeline, TypeName,
};

/// What the settings of `#[container(...)]` say, each checked when it is
/// read. A container that writes no `crate` reaches snapfit through
/// `::snapfit`.
#[derive(new)]
pub(super) struct ContainerSettings {
    #[new(default)]
    pub(super) mode: Option<Execution>,
    #[new(default)]
    pub(super) parent: Option<TypeName>,
    #[new(default)]
    pub(super) introspection: Introspection,
    #[new(default)]
    pub(super) leaf: LeafBuild,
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
        .step(read_mode)
        .step(read_parent)
        .step(read_introspection)
        .step(read_leaf_build)
        .step(read_runtime)
        .process(meta, ContainerSettings::new())
}

fn read_mode(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.mode = meta.mode.as_deref().map(execution_of).transpose()?;
    Ok(())
}

fn read_parent(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.parent = meta.parent.as_ref().map(parent_type).transpose()?;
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

fn read_runtime(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    settings.runtime = runtime_path(meta.runtime.clone())?;
    Ok(())
}

fn parent_type(parent: &ParentTypeMeta) -> Result<TypeName, DomainError> {
    TypeName::new(parent.0.clone())
}

/// `mode = "..."`, read by the adapter so that its error names the mode
/// without darling's location.
fn execution_of(mode: &str) -> Result<Execution, DomainError> {
    match mode {
        "sync" => Ok(Execution::Sync),
        "async" => Ok(Execution::Async),
        other => Err(AttributeProblem::Container {
            problem: ArgumentProblem::InvalidMode(other.to_string()),
        }
        .into()),
    }
}
