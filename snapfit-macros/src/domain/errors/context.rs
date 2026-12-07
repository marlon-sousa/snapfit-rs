//! Error: why a transient's `context`, once it reads, cannot be followed.

use derive_more::Display;
use thiserror::Error;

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
        "a &mut reference, which can be neither shared among its dependencies nor cloned for them; borrow it with &, such as context = &ReportRequest, or take it owned"
    )]
    Exclusive,
    #[display(
        "which holds {} snapfit cannot declare, {}; a context may have only its outer reference's lifetime, left out or written 'static, such as context = &ReportRequest",
        lifetimes_noun(_0),
        joined(_0)
    )]
    StrayLifetimes(Vec<StrayLifetime>),
    #[display(
        "which names Self, the container in its getter but another type in its provider and its factory's inputs; name the type itself"
    )]
    NamesSelf,
    #[display(
        "in which impl Trait or _ leaves a type for the compiler to infer, which generated code cannot name; write the type in full, such as context = &ReportRequest"
    )]
    Inferred,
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

fn lifetimes_noun(lifetimes: &[StrayLifetime]) -> &'static str {
    match lifetimes {
        [_] => "a lifetime",
        _ => "lifetimes",
    }
}

/// "'a", "'a and '_", or "'a, '_ and 'b".
fn joined(lifetimes: &[StrayLifetime]) -> String {
    let words: Vec<_> = lifetimes.iter().map(ToString::to_string).collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => words.concat(),
    }
}
