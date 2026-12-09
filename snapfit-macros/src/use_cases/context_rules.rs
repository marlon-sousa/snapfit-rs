//! Policy: what a field's `context` may not be, once it reads.

use crate::domain::{
    ContainerDeclaration, Context, ContextFlaw, ContextProblem, DependencyDeclaration,
    DependencyName, DomainError, Lifecycle, Suggestion,
};

#[cfg(test)]
mod tests;

/// The name a factory's inputs struct gives the context.
const INPUTS_FIELD: &str = "context";

/// Every refusal of every field's context: on a singleton, which has no
/// caller to pass it; a `&mut` reference, which can be neither shared nor
/// cloned; a lifetime no generated item declares; `Self`, which means
/// another type outside the container; and, on a factory transient, a
/// dependency whose inputs field would clash with the context's.
pub(crate) fn context_violations<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Vec<DomainError> {
    container
        .dependencies
        .iter()
        .flat_map(violations_of)
        .collect()
}

fn violations_of<F, T>(dependency: &DependencyDeclaration<F, T>) -> Vec<DomainError> {
    let Some(context) = &dependency.context else {
        return Vec::new();
    };
    let name = &dependency.name;
    let on_singleton = dependency
        .lifecycle
        .is_singleton()
        .then(|| on_singleton(name));
    let clashing_input = has_input_named_context(dependency).then(|| clashing_input(name));
    on_singleton
        .into_iter()
        .chain(
            flaws(context)
                .into_iter()
                .map(|flaw| flawed(name, context, flaw)),
        )
        .chain(clashing_input)
        .collect()
}

fn flaws<T>(context: &Context<T>) -> Vec<ContextFlaw> {
    let exclusive = context
        .borrowing
        .is_exclusive()
        .then(|| exclusive_flaw(context));
    let lifetimes = (!context.stray_lifetimes.is_empty()).then(|| stray_lifetimes_flaw(context));
    let names_self = context
        .self_mention
        .is_present()
        .then_some(ContextFlaw::NamesSelf);
    [exclusive, lifetimes, names_self]
        .into_iter()
        .flatten()
        .collect()
}

fn exclusive_flaw<T>(context: &Context<T>) -> ContextFlaw {
    ContextFlaw::Exclusive(suggestion(context))
}

fn stray_lifetimes_flaw<T>(context: &Context<T>) -> ContextFlaw {
    ContextFlaw::StrayLifetimes(context.stray_lifetimes.clone(), suggestion(context))
}

/// The user's own type as a plain `&`, when what it borrows leaves neither
/// a stray lifetime nor the outer one undeclared and the context names no
/// `Self`, or else the example.
fn suggestion<T>(context: &Context<T>) -> Suggestion {
    match &context.plain_reference {
        Some(plain) if plain.borrowed_lifetimes.is_none() && context.self_mention.is_absent() => {
            Suggestion::Written(plain.spelling.clone())
        }
        _ => Suggestion::Example,
    }
}

/// A transient built by a factory, whose inputs struct would hold both its
/// context and a dependency named `context`, written `r#context` or not.
fn has_input_named_context<F, T>(dependency: &DependencyDeclaration<F, T>) -> bool {
    dependency.lifecycle == Lifecycle::Transient
        && dependency.is_built_by_factory()
        && dependency
            .prerequisites
            .iter()
            .any(|prerequisite| prerequisite.field.as_str() == INPUTS_FIELD)
}

fn on_singleton(dependency: &DependencyName) -> DomainError {
    ContextProblem::OnSingleton {
        dependency: dependency.clone(),
    }
    .into()
}

fn flawed<T>(dependency: &DependencyName, context: &Context<T>, flaw: ContextFlaw) -> DomainError {
    ContextProblem::Flawed {
        dependency: dependency.clone(),
        context: context.shown.clone(),
        flaw,
    }
    .into()
}

fn clashing_input(dependency: &DependencyName) -> DomainError {
    ContextProblem::FactoryInputNamedContext {
        dependency: dependency.clone(),
    }
    .into()
}
