//! Error: why a transient's `context`, once it reads, cannot be followed.

use derive_more::Display;
use thiserror::Error;

use super::sentences::{joined, lifetimes_noun};
use crate::domain::declaration::StrayLifetime;
use crate::domain::names::{DependencyName, TypeName};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum ContextProblem {
    #[error(
        "field '{dependency}' is a singleton, built once with no caller to pass it a context; remove context, or mark the field #[transient] to build it for each caller"
    )]
    OnSingleton { dependency: DependencyName },
    #[error("field '{dependency}' takes the context '{context}', {flaw}")]
    Flawed {
        dependency: DependencyName,
        context: TypeName,
        flaw: ContextFlaw,
    },
    #[error(
        "field '{dependency}' is built by a factory whose inputs hold its context in a field named context, and it also lists a dependency named context; rename that dependency's field, or build '{dependency}' another way"
    )]
    FactoryInputNamedContext { dependency: DependencyName },
}

/// What is wrong with a context's type, each worded after the context it is in.
#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum ContextFlaw {
    #[display(
        "a &mut reference, which can be neither shared among its dependencies nor cloned for them; borrow it with &, such as {_0}, or take it owned"
    )]
    Exclusive(Suggestion),
    #[display(
        "which holds {} snapfit cannot declare, {}; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as {_1}",
        lifetimes_noun(_0),
        joined(_0)
    )]
    StrayLifetimes(Vec<StrayLifetime>, Suggestion),
    #[display(
        "which names Self, the container in its getter but another type in its provider and its factory's inputs; name the type itself"
    )]
    NamesSelf,
}

/// The context an error suggests: the user's own type borrowed plainly
/// when that would be accepted, or else an example.
#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum Suggestion {
    #[display("context = {_0}")]
    Written(TypeName),
    #[display("context = &ReportRequest")]
    Example,
}

impl ContextProblem {
    pub(crate) fn subject(&self) -> &DependencyName {
        match self {
            Self::OnSingleton { dependency }
            | Self::Flawed { dependency, .. }
            | Self::FactoryInputNamedContext { dependency } => dependency,
        }
    }
}
