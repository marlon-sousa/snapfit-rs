//! Entity: a container as the user declared it, before snapfit checks or plans it.
//!
//! `C` and `F` are the syntax of the container and of each field, which the
//! domain carries unread so that the emitter gets them back with each decision.

use derive_more::Display;
use derive_new::new;
use strum::EnumIs;

use crate::domain::dispatched_type::{DispatchExtension, DispatchedTypeDeclaration, WrittenType};
use crate::domain::names::{ContainerName, DependencyName, FunctionName, SetterName};

mod borrowed;
mod container_settings;
mod context;
mod field_defaults;
mod field_type;
#[cfg(test)]
mod tests;

pub(crate) use container_settings::{
    Concurrency, ConcurrencySetting, Introspection, ParentSetting, TypeParameters,
};
pub(crate) use context::{
    BorrowedLifetimes, Borrowing, Context, PlainReference, SelfMention, StrayLifetime,
};
pub(crate) use field_defaults::{FieldDefaults, FieldSetting};
pub(crate) use field_type::{Implementation, TypeShape, TypeSpelling};

/// A field's lifecycle, shown as the attribute that declares it.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default, Display)]
#[display(rename_all = "lowercase")]
pub(crate) enum Lifecycle {
    /// Built once when the container is, and shared by every reader.
    #[default]
    Singleton,
    /// Built again for every reader, and never stored.
    Transient,
}

#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Execution {
    #[default]
    Sync,
    /// Awaited where it is built.
    Async,
}

/// Whether what builds a value can fail, `fallible = true`.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Fallibility {
    #[default]
    Infallible,
    /// Returns a `Result`, whose error the container's construction returns.
    Fallible,
}

#[derive(EnumIs, Debug, Clone, PartialEq, Eq)]
pub(crate) enum Construction {
    /// An associated function of the dependency's type.
    Constructor(Constructor),
    /// The `build_<field>` method the user writes in the container's factories trait.
    Factory,
    /// The type's builder, with one setter per prerequisite.
    Builder(BuilderMethods),
}

/// The functions a builder chain starts and finishes with.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct BuilderMethods {
    /// The type's associated function that returns its builder.
    pub(crate) start: FunctionName,
    /// The builder's method that returns the value.
    pub(crate) finish: FunctionName,
}

/// One sibling entry of `deps = [...]`.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Prerequisite {
    /// The container's field the value comes from.
    pub(crate) field: DependencyName,
    /// `disk` in `disk = folder_files`: the builder setter that takes it, when
    /// it is not the field's own name.
    #[new(default)]
    pub(crate) label: Option<SetterName>,
}

impl Prerequisite {
    /// The builder setter that takes this value: its label, or the field's name.
    pub(crate) fn setter(&self) -> SetterName {
        self.label.clone().unwrap_or_else(|| self.field.as_setter())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum Constructor {
    #[default]
    New,
    /// `Default::default()`, which takes no prerequisites.
    Default,
    Named(FunctionName),
}

/// Whether the field's name in PascalCase can name a variant of an error enum.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum VariantNaming {
    #[default]
    Identifier,
    /// Such as `_1`, which gives `1`, or `self_`, which gives `Self`.
    NotAnIdentifier,
}

#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DependencyDeclaration<F, T = ()> {
    pub(crate) name: DependencyName,
    pub(crate) syntax: F,
    #[new(default)]
    pub(crate) lifecycle: Lifecycle,
    /// `async = ...`, as written or as the container's `field_defaults` give it.
    #[new(default)]
    pub(crate) execution: FieldSetting<Execution>,
    /// `fallible = ...`, as written or as the container's `field_defaults` give it.
    #[new(default)]
    pub(crate) fallibility: FieldSetting<Fallibility>,
    /// `build = ...`, absent when the field writes none.
    #[new(default)]
    pub(crate) construction: Option<Construction>,
    #[new(default)]
    pub(crate) shape: TypeShape,
    #[new(default)]
    pub(crate) written_type: WrittenType,
    #[new(default)]
    pub(crate) spelling: TypeSpelling,
    /// How the type `implementation = ...` names is written, absent when
    /// the field names none.
    #[new(default)]
    pub(crate) implementation_spelling: Option<TypeSpelling>,
    #[new(default)]
    pub(crate) implementation: Implementation<T>,
    /// `context = <Type>`, absent when the field writes none.
    #[new(default)]
    pub(crate) context: Option<Context>,
    /// `error = <Type>`, absent when the field writes none.
    #[new(default)]
    pub(crate) error: Option<T>,
    #[new(default)]
    pub(crate) variant_naming: VariantNaming,
    /// The siblings the field is built from: passed to a constructor in order,
    /// by name to a factory, and each to its own setter of a builder.
    #[new(default)]
    pub(crate) prerequisites: Vec<Prerequisite>,
    /// `parent(name)` entries of `deps`, which name a parent container's dependency.
    #[new(default)]
    pub(crate) parent_prerequisites: Vec<DependencyName>,
}

impl<F, T> DependencyDeclaration<F, T> {
    /// Whether the field writes `build = factory`.
    pub(crate) fn is_built_by_factory(&self) -> bool {
        self.construction
            .as_ref()
            .is_some_and(Construction::is_factory)
    }

    /// Whether what builds the field is awaited.
    pub(crate) fn is_async(&self) -> bool {
        self.execution.value().is_async()
    }

    /// Whether what builds the field returns a `Result`.
    pub(crate) fn is_fallible(&self) -> bool {
        self.fallibility.value().is_fallible()
    }
}

#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct ContainerDeclaration<C, F, S = (), T = ()> {
    pub(crate) name: ContainerName,
    pub(crate) syntax: C,
    #[new(default)]
    pub(crate) type_parameters: TypeParameters,
    #[new(default)]
    pub(crate) parent: Option<ParentSetting>,
    #[new(default)]
    pub(crate) introspection: Introspection,
    #[new(default)]
    pub(crate) concurrency: ConcurrencySetting,
    /// `field_defaults(...)`: how the fields are built when they do not say.
    #[new(default)]
    pub(crate) field_defaults: FieldDefaults,
    /// In the order the fields are declared.
    #[new(default)]
    pub(crate) dependencies: Vec<DependencyDeclaration<F, T>>,
    /// Each `static_dispatch_for`, in the order written.
    #[new(default)]
    pub(crate) dispatched_types: Vec<DispatchedTypeDeclaration<S>>,
    /// Each `extend_static_dispatch` present in the build, in the order written.
    #[new(default)]
    pub(crate) extensions: Vec<DispatchExtension<T>>,
}
