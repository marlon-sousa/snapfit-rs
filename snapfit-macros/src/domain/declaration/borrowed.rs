//! Entity: a declaration whose syntax is borrowed from another, so that a plan
//! can point into the declaration it was made from. Plays the role of its parent.

use super::{ContainerDeclaration, DependencyDeclaration};

impl<C, F, S: Clone, T: Clone> ContainerDeclaration<C, F, S, T> {
    /// The declaration with every syntax borrowed from this one.
    pub(crate) fn borrowed(&self) -> ContainerDeclaration<&C, &F, S, T> {
        ContainerDeclaration {
            name: self.name.clone(),
            syntax: &self.syntax,
            type_parameters: self.type_parameters,
            parent: self.parent.clone(),
            introspection: self.introspection,
            concurrency: self.concurrency,
            field_defaults: self.field_defaults.clone(),
            dependencies: self
                .dependencies
                .iter()
                .map(DependencyDeclaration::borrowed)
                .collect(),
            dispatched_types: self.dispatched_types.clone(),
            extensions: self.extensions.clone(),
        }
    }
}

impl<F, T: Clone> DependencyDeclaration<F, T> {
    /// The declaration with its syntax borrowed from this one.
    pub(crate) fn borrowed(&self) -> DependencyDeclaration<&F, T> {
        DependencyDeclaration {
            name: self.name.clone(),
            syntax: &self.syntax,
            lifecycle: self.lifecycle,
            execution: self.execution,
            fallibility: self.fallibility,
            construction: self.construction.clone(),
            shape: self.shape,
            written_type: self.written_type.clone(),
            spelling: self.spelling,
            implementation_spelling: self.implementation_spelling,
            implementation: self.implementation.clone(),
            context: self.context.clone(),
            error: self.error.clone(),
            variant_naming: self.variant_naming,
            prerequisites: self.prerequisites.clone(),
            parent_prerequisites: self.parent_prerequisites.clone(),
        }
    }
}
