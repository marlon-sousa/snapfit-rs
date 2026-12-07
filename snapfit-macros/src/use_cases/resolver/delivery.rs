//! Policy: how each prerequisite's value reaches the dependent that lists it.

use strum::EnumIs;

use super::walk::Resolved;
use crate::domain::{
    Borrowing, Construction, Context, ContextPassing, Delivery, DependencyDeclaration, Lifecycle,
    Link,
};

#[cfg(test)]
mod tests;

/// How a prerequisite reaches its dependent, before an owned context is
/// told apart as cloned or moved.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    Value,
    Provider,
    WithContext,
}

/// A link to each prerequisite, in the order `deps` lists them.
///
/// A singleton receives a provider of each transient it lists, so that it
/// never keeps one value built at boot. A transient receives a fresh value
/// of each transient it lists, built with its own context when that
/// transient's context is the same type, and the provider when it cannot
/// supply the context: when it has none or another, and whenever a factory
/// builds it, which passes any context it chooses. An owned context is
/// cloned for every dependency that takes it but the last, which takes the
/// context itself.
pub(super) fn links_of<F, T: PartialEq>(
    dependent: &DependencyDeclaration<F, T>,
    prerequisites: Vec<Resolved<F, T>>,
) -> Vec<Link<F>> {
    let reaches: Vec<_> = prerequisites
        .iter()
        .map(|prerequisite| reach_of(dependent, prerequisite))
        .collect();
    let passing = Passing {
        borrowing: dependent.context.as_ref().map(borrowing_of),
        last: reaches.iter().rposition(Reach::is_with_context),
    };
    let deliveries = reaches
        .into_iter()
        .enumerate()
        .map(|reach| passing.delivery(reach));
    prerequisites
        .into_iter()
        .zip(deliveries)
        .map(link)
        .collect()
}

/// How the dependent's context reaches the links that take it.
struct Passing {
    /// How the dependent's own context is borrowed, if it has one.
    borrowing: Option<Borrowing>,
    /// The position of the last link that takes the context.
    last: Option<usize>,
}

impl Passing {
    /// A link that takes the context gets it as the dependent's borrowing
    /// allows: the same reference, or a clone of an owned context for each
    /// link but the last, which takes the context itself.
    fn delivery(&self, (position, reach): (usize, Reach)) -> Delivery {
        match (reach, self.borrowing) {
            (Reach::Value, _) => Delivery::Value,
            (Reach::Provider, _) => Delivery::Provider,
            (Reach::WithContext, Some(Borrowing::Shared | Borrowing::SharedStatic)) => {
                Delivery::WithContext(ContextPassing::Shared)
            }
            (Reach::WithContext, _) if Some(position) == self.last => {
                Delivery::WithContext(ContextPassing::Moved)
            }
            (Reach::WithContext, _) => Delivery::WithContext(ContextPassing::Cloned),
        }
    }
}

fn link<F, T>((prerequisite, delivery): (Resolved<F, T>, Delivery)) -> Link<F> {
    Link::new(prerequisite.step, delivery)
}

/// Whether `needed`, a field `dependent` lists, reaches it as its
/// provider; read from the declarations, before they are resolved.
pub(in crate::use_cases) fn receives_provider<F, T: PartialEq>(
    dependent: &DependencyDeclaration<F, T>,
    needed: &DependencyDeclaration<F, T>,
) -> bool {
    reach(dependent, needed.lifecycle, needed.context.as_ref()).is_provider()
}

fn reach_of<F, T: PartialEq>(
    dependent: &DependencyDeclaration<F, T>,
    prerequisite: &Resolved<F, T>,
) -> Reach {
    reach(
        dependent,
        prerequisite.step.lifecycle,
        prerequisite.context.as_ref(),
    )
}

/// How a field whose lifecycle is `needed`, and which takes `context`,
/// reaches `dependent`.
fn reach<F, T: PartialEq>(
    dependent: &DependencyDeclaration<F, T>,
    needed: Lifecycle,
    context: Option<&Context<T>>,
) -> Reach {
    let factory = dependent
        .construction
        .as_ref()
        .is_some_and(Construction::is_factory);
    match (dependent.lifecycle, needed, context) {
        (_, Lifecycle::Singleton, _) => Reach::Value,
        (Lifecycle::Singleton, Lifecycle::Transient, _) => Reach::Provider,
        (Lifecycle::Transient, Lifecycle::Transient, None) => Reach::Value,
        (Lifecycle::Transient, Lifecycle::Transient, Some(_)) if factory => Reach::Provider,
        (Lifecycle::Transient, Lifecycle::Transient, Some(taken))
            if dependent
                .context
                .as_ref()
                .is_some_and(|own| own.compared == taken.compared) =>
        {
            Reach::WithContext
        }
        (Lifecycle::Transient, Lifecycle::Transient, Some(_)) => Reach::Provider,
    }
}

fn borrowing_of<T>(context: &Context<T>) -> Borrowing {
    context.borrowing
}
