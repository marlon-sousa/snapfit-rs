//! Entity: how a container is built, step by step, as the emitter writes it.

use std::rc::Rc;

use derive_new::new;
use strum::EnumIs;

use crate::domain::declaration::{
    Borrowing, BuilderMethods, Concurrency, Constructor, Execution, Fallibility, Lifecycle,
};
use crate::domain::dispatched_type::{Dispatch, DispatchedTypePlan};
use crate::domain::names::DependencyName;

mod binding;
mod check;
mod fresh_values;
#[cfg(test)]
mod tests;

pub(crate) use binding::Binding;
pub(crate) use check::Check;
pub(crate) use fresh_values::{FreshValues, Gathering};

#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wrapping {
    None,
    /// The constructor builds `T`, and the field holds `Arc<T>`.
    Arc,
    /// The constructor builds an implementation, and the field holds its
    /// variant of the dispatched type.
    Variant,
    /// The constructor builds an implementation, and the field holds its
    /// variant of the dispatched type in an `Arc`.
    ArcOfVariant,
}

#[derive(EnumIs, Debug, Clone, PartialEq, Eq)]
pub(crate) enum Call {
    Constructor {
        constructor: Constructor,
        wrapping: Wrapping,
    },
    /// The field's `build_<field>` method of the container's factories trait.
    Factory,
    /// The type's builder, with one setter per prerequisite.
    Builder {
        methods: BuilderMethods,
        wrapping: Wrapping,
    },
}

#[derive(new, Debug, PartialEq, Eq)]
pub(crate) struct Step<F> {
    pub(crate) name: DependencyName,
    pub(crate) syntax: F,
    pub(crate) lifecycle: Lifecycle,
    pub(crate) execution: Execution,
    pub(crate) fallibility: Fallibility,
    pub(crate) call: Call,
    #[new(default)]
    pub(crate) dispatch: Dispatch,
    /// How the getter of a transient with a `context` takes it, absent
    /// when the field has none.
    #[new(default)]
    pub(crate) context: Option<Borrowing>,
    /// Whether building one value is awaited: its own build, or that of a
    /// fresh value it receives, at any depth.
    #[new(default)]
    pub(crate) value_execution: Execution,
    /// Whether building one value can fail: its own build, or that of a fresh
    /// value it receives, at any depth.
    #[new(default)]
    pub(crate) value_fallibility: Fallibility,
    /// Whether building one value joins fresh values anywhere in its chain
    /// under `concurrent_build = true`.
    #[new(default)]
    pub(crate) value_gathering: Gathering,
    #[new(default)]
    pub(crate) binding: Binding,
    /// How a value of this step, built by a sync call in sync code, is
    /// checked to be the type its call builds.
    #[new(default)]
    pub(crate) sync_check: Check,
    /// How a value of this step, built by a sync call in async code, is
    /// checked to be the type its call builds.
    #[new(default)]
    pub(crate) async_check: Check,
    #[new(default)]
    pub(crate) error_report: ErrorReport<F>,
    /// What is passed to the call, in the order `deps` lists it.
    pub(crate) prerequisites: Vec<Link<F>>,
    /// For a transient, the singletons building its value needs, directly or
    /// through the transients it is passed, each once: what its provider
    /// holds. Empty for a singleton, which has no provider.
    #[new(default)]
    pub(crate) held: Vec<Rc<Step<F>>>,
    /// The singletons building one value reads, directly or through the
    /// transients it is passed, each once: what a concurrent build of a
    /// singleton awaits before it starts.
    #[new(default)]
    pub(crate) read: Vec<Rc<Step<F>>>,
}

/// How a transient's getter reports the first failure of its value.
#[derive(EnumIs, Debug, PartialEq, Eq, Default)]
pub(crate) enum ErrorReport<F> {
    /// Boxed into `BuildError`, also when the value cannot fail.
    #[default]
    Boxed,
    /// In the getter's own error enum: the fallible steps of the chain it
    /// receives as fresh values, in construction order, each once. The step
    /// itself follows them when it can fail itself.
    Typed(Vec<Rc<Step<F>>>),
}

/// A prerequisite of a step: the step it needs, and how its value reaches the dependent.
#[derive(new, Debug, PartialEq, Eq)]
pub(crate) struct Link<F> {
    pub(crate) step: Rc<Step<F>>,
    pub(crate) delivery: Delivery,
    #[new(default)]
    pub(crate) gathering: Gathering,
}

#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Delivery {
    /// A clone of a singleton, or a fresh value of a transient, built for the dependent alone.
    Value,
    /// The transient's provider, which makes its values whenever the dependent asks.
    Provider,
    /// A fresh value of a transient, built with the dependent's own context.
    WithContext(ContextPassing),
}

/// How a dependent's context reaches a dependency built with it.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextPassing {
    /// The same reference, for a borrowed context.
    Shared,
    /// A clone of an owned context, which a later dependency takes too.
    Cloned,
    /// The owned context itself, to the last dependency that takes it.
    Moved,
}

#[derive(new, Debug, PartialEq, Eq)]
pub(crate) struct ConstructionPlan<C, F, S = (), T = ()> {
    pub(crate) syntax: C,
    pub(crate) execution: Execution,
    /// Whether building the container can fail, which a fallible singleton makes it.
    pub(crate) fallibility: Fallibility,
    /// Every step after the steps it needs.
    pub(crate) construction_order: Vec<Rc<Step<F>>>,
    /// The same steps, in the order the fields are declared.
    pub(crate) declaration_order: Vec<Rc<Step<F>>>,
    /// In the order their `static_dispatch_for` are written.
    pub(crate) dispatched_types: Vec<DispatchedTypePlan<S, T>>,
    /// Whether the async values of a build are built concurrently.
    #[new(default)]
    pub(crate) concurrency: Concurrency,
    /// The singletons another singleton reads, which a concurrent build shares.
    #[new(default)]
    pub(crate) shared: Vec<Rc<Step<F>>>,
}

impl<C, F, S, T> ConstructionPlan<C, F, S, T> {
    pub(crate) fn singletons(&self) -> impl Iterator<Item = &Step<F>> {
        self.construction_order
            .iter()
            .map(Rc::as_ref)
            .filter(is_singleton)
    }
}

fn is_singleton<F>(step: &&Step<F>) -> bool {
    step.lifecycle.is_singleton()
}

/// Whether a concurrent build shares a singleton's value with the builds
/// that read it.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sharing {
    /// No other singleton reads it.
    Alone,
    /// Another singleton reads it, so its build is shared and its value
    /// kept in an `Arc` while it is.
    Shared,
}

impl<C, F, S, T> ConstructionPlan<C, F, S, T> {
    /// Whether a concurrent build shares `singleton`.
    pub(crate) fn sharing(&self, singleton: &Step<F>) -> Sharing {
        if self.shared.iter().any(|shared| is_step(shared, singleton)) {
            Sharing::Shared
        } else {
            Sharing::Alone
        }
    }
}

/// Whether `shared` is the very step `step`.
fn is_step<F>(shared: &Rc<Step<F>>, step: &Step<F>) -> bool {
    std::ptr::eq(shared.as_ref(), step)
}
