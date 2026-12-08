//! Error: what makes snapfit refuse a container or a dispatched trait, each
//! worded as the sentence the compiler shows, which must read well spoken by
//! a screen reader.

mod accumulated;
mod arguments;
mod asynchrony;
mod attribute;
mod build;
mod builder;
mod context;
mod declaration;
mod dispatched_trait;
mod feature;
mod graph;
mod sentences;
mod static_dispatch;
mod subject;
mod trait_objects;
mod typed_error;

use thiserror::Error;

use crate::domain::dispatched_trait::SettingPosition;
use crate::domain::names::DependencyName;

pub(crate) use accumulated::{DomainErrors, Pipeline};
pub(crate) use arguments::ArgumentProblem;
pub(crate) use asynchrony::AsyncProblem;
pub(crate) use attribute::AttributeProblem;
pub(crate) use build::{BuildProblem, InfallibleBuild};
pub(crate) use builder::BuilderProblem;
pub(crate) use context::{ContextFlaw, ContextProblem, Suggestion};
pub(crate) use declaration::DeclarationProblem;
pub(crate) use dispatched_trait::{DispatchProblem, ItemProblem, SettingProblem};
pub(crate) use feature::{Feature, FeatureProblem};
pub(crate) use graph::GraphProblem;
pub(crate) use static_dispatch::{DispatchAttributeKind, StaticDispatchProblem, Unreadability};
pub(crate) use subject::DispatchSubject;
pub(crate) use trait_objects::TraitObjectProblem;
pub(crate) use typed_error::TypedErrorProblem;

#[cfg(test)]
mod tests;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub(crate) enum DomainError {
    #[error(transparent)]
    Declaration(#[from] DeclarationProblem),
    #[error(transparent)]
    Attribute(#[from] AttributeProblem),
    #[error(transparent)]
    Graph(#[from] GraphProblem),
    #[error(transparent)]
    Build(#[from] BuildProblem),
    #[error(transparent)]
    Builder(#[from] BuilderProblem),
    #[error(transparent)]
    Async(#[from] AsyncProblem),
    #[error(transparent)]
    Context(#[from] ContextProblem),
    #[error(transparent)]
    TypedError(#[from] TypedErrorProblem),
    #[error("field '{dependency}' {}", problem.worded(dependency))]
    TraitObject {
        dependency: DependencyName,
        problem: TraitObjectProblem,
    },
    #[error(transparent)]
    DispatchedTrait(#[from] DispatchProblem),
    #[error(transparent)]
    StaticDispatch(#[from] StaticDispatchProblem),
    #[error(transparent)]
    Feature(#[from] FeatureProblem),
    /// A problem of one setting of an attribute, read alone, which the
    /// diagnostic points at: the container's setting, or, when the problem
    /// is about a field, the field's.
    #[error("{problem}")]
    Setting {
        position: SettingPosition,
        problem: Box<DomainError>,
    },
}

impl DomainError {
    /// The error, about the setting at `position`.
    pub(crate) fn at_setting(self, position: SettingPosition) -> Self {
        Self::Setting {
            position,
            problem: Box::new(self),
        }
    }
}
