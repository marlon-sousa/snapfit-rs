//! Adapter: reads the settings of `#[container(...)]`, each apart from the
//! others. Plays the role of its parent.

use super::build_setting::{self, LeafBuild};
use super::darling_models::ContainerAttrMeta;
use super::runtime_path::{default_runtime_path, runtime_path};
use crate::domain::{
    ArgumentProblem, AttributeProblem, DomainError, DomainErrors, Execution, Introspection,
    Pipeline, TypeName,
};

/// What the settings of `#[container(...)]` say, each checked when it is read.
pub(super) struct ContainerSettings {
    pub(super) mode: Option<Execution>,
    pub(super) parent: Option<TypeName>,
    pub(super) introspection: Introspection,
    pub(super) leaf: LeafBuild,
    pub(super) runtime: syn::Path,
}

/// Written by hand: a container that writes no `crate` reaches snapfit
/// through `::snapfit`, which no derive can give a `syn::Path`.
impl Default for ContainerSettings {
    fn default() -> Self {
        Self {
            mode: None,
            parent: None,
            introspection: Introspection::default(),
            leaf: LeafBuild::default(),
            runtime: default_runtime_path(),
        }
    }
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
        .process(meta, ContainerSettings::default())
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

fn parent_type(parent: &super::darling_models::ParentTypeMeta) -> Result<TypeName, DomainError> {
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
