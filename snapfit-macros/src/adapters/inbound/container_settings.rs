//! Adapter: reads the settings of `#[container(...)]`, each apart from the
//! others. Plays the role of its parent.

use derive_new::new;

use super::darling_models::{
    BooleanMeta, ContainerAttrMeta, Enclosable, IntrospectionMeta, ParentTypeMeta,
};
use super::field_defaults::{WrittenFieldDefaults, field_defaults};
use super::runtime_path::{default_runtime_path, runtime_path};
use crate::domain::{
    Accepted, ArgumentProblem, AttributeProblem, BooleanProblem, Concurrency, DomainError,
    DomainErrors, Introspection, ParentSetting, Pipeline, ShapeProblem, TypeName,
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
    /// The problems found that leave the settings readable, such as a
    /// setting written again inside `field_defaults`.
    #[new(default)]
    refused: Vec<DomainError>,
}

/// The container's settings, with the problems that leave them readable, or
/// every problem they have. Each setting is checked apart from the others:
/// one rescued from an attribute that does not read is checked alone.
pub(super) fn container_settings(
    meta: &ContainerAttrMeta,
) -> Result<Accepted<ContainerSettings>, DomainErrors> {
    let mut settings = ContainerSettings::new();
    let read = Pipeline::new()
        .step(read_parent)
        .step(read_introspection)
        .step(read_field_defaults)
        .step(read_concurrency)
        .step(read_runtime)
        .run(meta, &mut settings);
    let refused = std::mem::take(&mut settings.refused);
    Accepted::of(read.map(|()| settings), refused)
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
    settings.introspection = match &meta.introspection {
        None => Introspection::Off,
        Some(Enclosable::Value(IntrospectionMeta::Written(introspection))) => *introspection,
        Some(Enclosable::Enclosed {
            inside: Some(IntrospectionMeta::Written(Introspection::On)),
            ..
        }) => Introspection::On,
        Some(Enclosable::Value(IntrospectionMeta::NotABoolean(written))) => {
            return Err(container_problem(ArgumentProblem::Boolean(
                BooleanProblem::NotAnIntrospectionValue(written.clone()),
            ))
            .into());
        }
        Some(Enclosable::Enclosed { enclosure, .. }) => {
            return Err(container_problem(ArgumentProblem::Shape(Box::new(
                ShapeProblem::IntrospectionEnclosed(*enclosure),
            )))
            .into());
        }
    };
    Ok(())
}

fn read_field_defaults(
    meta: &ContainerAttrMeta,
    settings: &mut ContainerSettings,
) -> Result<(), DomainErrors> {
    let Accepted { value, refused } = field_defaults(meta.field_defaults.as_ref())?;
    settings.field_defaults = value;
    settings.refused.extend(refused);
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
fn parent_of(parent: &Enclosable<ParentTypeMeta>) -> Result<ParentSetting, DomainError> {
    match parent {
        Enclosable::Value(ParentTypeMeta::Named(name)) => {
            TypeName::new(name.clone()).map(ParentSetting::Named)
        }
        Enclosable::Value(ParentTypeMeta::Bare) => Ok(ParentSetting::Bare),
        Enclosable::Value(ParentTypeMeta::NotAPath(written)) => Err(container_problem(
            ArgumentProblem::Shape(Box::new(ShapeProblem::ParentNotAPath(written.clone()))),
        )),
        Enclosable::Enclosed { .. } => Ok(ParentSetting::Enclosed),
    }
}

/// `concurrent_build = true` or `false`, or sequential when it is left out.
fn concurrency_of(written: Option<&BooleanMeta>) -> Result<Concurrency, DomainError> {
    let problem = match written {
        None | Some(BooleanMeta::False) => return Ok(Concurrency::Sequential),
        Some(BooleanMeta::True(_)) => return Ok(Concurrency::Concurrent),
        Some(BooleanMeta::Bare) => ArgumentProblem::Boolean(BooleanProblem::BareConcurrentBuild),
        Some(BooleanMeta::Enclosed(enclosure)) => {
            ArgumentProblem::Boolean(BooleanProblem::ConcurrentBuildEnclosed(*enclosure))
        }
        Some(BooleanMeta::NotABoolean(written)) => {
            ArgumentProblem::Boolean(BooleanProblem::NotAConcurrentBuildValue(written.clone()))
        }
    };
    Err(container_problem(problem))
}
