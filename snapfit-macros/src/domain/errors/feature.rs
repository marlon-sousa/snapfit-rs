//! Error: a feature snapfit refuses, because it is not implemented yet.

use derive_more::Display;
use thiserror::Error;

use crate::domain::names::{ContainerName, DependencyName};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum FeatureProblem {
    #[error("{0} is planned for a future version of snapfit and is not implemented yet")]
    NotYetImplemented(Feature),
}

impl FeatureProblem {
    pub(crate) fn subject(&self) -> Option<&DependencyName> {
        match self {
            Self::NotYetImplemented(feature) => feature.dependency(),
        }
    }
}

/// A feature snapfit refuses, as its diagnostic names it.
#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum Feature {
    #[display("#[container(parent = ...)]")]
    ParentContainer,
    #[display("#[container(introspection = true)]")]
    Introspection,
    #[display("generic parameters on container '{container}'")]
    GenericContainer { container: ContainerName },
    #[display("parent dependency 'parent({parent})' on dependency '{dependency}'")]
    ParentDependency {
        parent: DependencyName,
        dependency: DependencyName,
    },
    #[display("error = <Type> on singleton dependency '{dependency}'")]
    SingletonError { dependency: DependencyName },
    #[display("#[snapfit::static_dispatch(remote = ...)]")]
    RemoteStaticDispatch,
}

impl Feature {
    pub(crate) fn dependency(&self) -> Option<&DependencyName> {
        match self {
            Self::ParentDependency { dependency, .. } | Self::SingletonError { dependency } => {
                Some(dependency)
            }
            Self::ParentContainer
            | Self::Introspection
            | Self::GenericContainer { .. }
            | Self::RemoteStaticDispatch => None,
        }
    }
}
