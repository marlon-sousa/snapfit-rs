//! Policy: orders the declared dependencies so that each is built after the
//! ones it needs, links every step to its prerequisites' steps, and finds
//! every duplicate, unknown prerequisite and cycle on the way.

mod call;
mod cycle;
mod delivery;
mod error_report;
mod prerequisites;
mod refusals;
mod resolved_steps;
mod step;
#[cfg(test)]
mod tests;
mod walk;

pub(super) use delivery::receives_provider;
use error_report::unnamed_variant;
use refusals::duplicate;
pub(crate) use resolved_steps::ResolvedSteps;
use step::step_of;
use walk::{Declared, OnPath, Outcome, Placed, Resolved};

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::domain::{
    Constructor, ContainerDeclaration, DependencyDeclaration, DependencyName, DomainError,
    DomainErrors,
};
use crate::use_cases::static_dispatch::{DispatchedNames, dispatch_of};

/// Orders and links the steps, or reports every problem the graph of
/// dependencies has.
///
/// Dependencies are visited in declaration order, each after its
/// prerequisites, so the construction order follows the fields wherever the
/// graph allows it.
pub(crate) fn resolve<C: Clone, F: Clone, S: Clone, T: Clone + PartialEq>(
    declaration: &ContainerDeclaration<C, F, S, T>,
) -> Result<ResolvedSteps<C, F>, DomainErrors> {
    let ContainerDeclaration {
        syntax,
        dependencies,
        field_defaults,
        dispatched_types,
        ..
    } = declaration.clone();
    let declared = dispatched_types.into_iter().collect();
    let mut resolver = Resolver::new(dependencies, field_defaults.leaf, declared);
    for name in resolver.declared.clone() {
        resolver.visit(&name);
    }
    DomainErrors::check(resolver.errors)?;
    Ok(ResolvedSteps::new(syntax, resolver.construction_order))
}

struct Resolver<F, T> {
    /// Field names in declaration order, the first of any duplicates only.
    declared: Vec<DependencyName>,
    pending: HashMap<DependencyName, Declared<F, T>>,
    /// The dependencies being built, each needed by the one before it.
    path: Vec<OnPath>,
    built: HashMap<DependencyName, Resolved<F, T>>,
    failed: HashSet<DependencyName>,
    construction_order: Vec<Placed<F>>,
    errors: Vec<DomainError>,
    /// How a field with no `deps` and no `build` of its own is built.
    leaf: Constructor,
    /// The names the container's `static_dispatch_for` declare.
    dispatched: DispatchedNames,
}

impl<F, T: Clone + PartialEq> Resolver<F, T> {
    fn new(
        dependencies: Vec<DependencyDeclaration<F, T>>,
        leaf: Constructor,
        dispatched: DispatchedNames,
    ) -> Self {
        let mut resolver = Self {
            declared: Vec::with_capacity(dependencies.len()),
            pending: HashMap::with_capacity(dependencies.len()),
            path: Vec::new(),
            built: HashMap::new(),
            failed: HashSet::new(),
            construction_order: Vec::with_capacity(dependencies.len()),
            errors: Vec::new(),
            leaf,
            dispatched,
        };
        for dependency in dependencies {
            resolver.declare(dependency);
        }
        resolver
    }

    fn declare(&mut self, declaration: DependencyDeclaration<F, T>) {
        if self.pending.contains_key(&declaration.name) {
            self.errors.push(duplicate(declaration.name));
            return;
        }
        let position = self.declared.len();
        self.declared.push(declaration.name.clone());
        let name = declaration.name.clone();
        self.pending.insert(
            name,
            Declared {
                position,
                declaration,
            },
        );
    }

    fn visit(&mut self, name: &DependencyName) -> Outcome<F, T> {
        if let Some(resolved) = self.built.get(name) {
            return Outcome::Built(resolved.clone());
        }
        if self.failed.contains(name) {
            return Outcome::Failed;
        }
        if let Some(start) = self.path.iter().position(|on_path| &on_path.name == name) {
            self.errors
                .extend(cycle::cycle_through(self.path.iter().skip(start)));
            return Outcome::Failed;
        }
        self.pending
            .remove(name)
            .map_or(Outcome::Unknown, |declared| self.build(declared))
    }

    fn build(&mut self, declared: Declared<F, T>) -> Outcome<F, T> {
        let Declared {
            position,
            declaration,
        } = declared;
        self.path.push(OnPath {
            position,
            name: declaration.name.clone(),
        });
        let prerequisites = self.prerequisites_of(&declaration);
        self.path.pop();
        let dispatched = self.dispatched.held_by(&declaration);
        let call = call::call_for(&declaration, &self.leaf, dispatched);
        match (prerequisites, call) {
            (Some(prerequisites), Ok(call)) => {
                let context = declaration.context.clone();
                let naming = declaration.variant_naming;
                let step = step_of(declaration, call, dispatch_of(dispatched), prerequisites);
                self.errors.extend(unnamed_variant(&step, naming));
                let step = Rc::new(step);
                self.finish(position, Resolved { step, context })
            }
            (_, call) => {
                self.errors.extend(call.err());
                self.failed.insert(declaration.name);
                Outcome::Failed
            }
        }
    }

    fn finish(&mut self, position: usize, resolved: Resolved<F, T>) -> Outcome<F, T> {
        self.built
            .insert(resolved.step.name.clone(), resolved.clone());
        self.construction_order.push(Placed {
            position,
            step: Rc::clone(&resolved.step),
        });
        Outcome::Built(resolved)
    }
}
