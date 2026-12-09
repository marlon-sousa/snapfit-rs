//! Adapter: the field read so far, which each step of reading adds a part
//! to, and the declaration it builds. Plays the role of its parent.

use derive_new::new;
use quote::quote;

use super::super::build_setting::WrittenBuild;
use super::super::darling_models::DependencyAttrMeta;
use super::super::type_inspector::{compact_type_tokens, type_shape, written_type};
use super::deps::Deps;
use super::implementation::WrittenImplementation;
use super::settings::{Settings, read_settings};
use super::written::{WrittenField, field_syntax};
use crate::adapters::syntax::{FieldDeclaration, pascal_case};
use crate::domain::{
    AttributeProblem, DependencyDeclaration, DependencyName, DomainError, DomainErrors, Execution,
    Fallibility, Implementation, Lifecycle, TypeName, Variant, VariantNaming,
};

/// A field with its name, which every problem about it names.
#[derive(new)]
pub(super) struct NamedField<'a> {
    pub(super) field: &'a syn::Field,
    pub(super) name: DependencyName,
    pub(super) ident: syn::Ident,
}

/// `#[singleton(...)]` or `#[transient(...)]`, with the settings it holds.
#[derive(new)]
pub(super) struct LifecycleAttribute {
    lifecycle: Lifecycle,
    meta: DependencyAttrMeta,
}

/// The field, with the parts each step has read.
#[derive(new)]
pub(super) struct FieldBuilder<'a> {
    named: &'a NamedField<'a>,
    #[new(default)]
    pub(super) attribute: Option<LifecycleAttribute>,
}

impl FieldBuilder<'_> {
    /// The declaration, or why the field cannot be one: it has no lifecycle
    /// attribute, or its settings do not read.
    pub(super) fn build(self) -> Result<FieldDeclaration, DomainErrors> {
        let Some(LifecycleAttribute { lifecycle, meta }) = self.attribute else {
            return Err(unannotated(&self.named.name).into());
        };
        let Settings {
            build,
            deps,
            fallible,
            asynchrony,
            implementation,
            context,
            error,
        } = read_settings(&self.named.name, &meta)?;
        let (context_type, context) = context.unzip();
        let execution = if asynchrony.is_some() {
            Execution::Async
        } else {
            Execution::Sync
        };
        let fallibility = if fallible.is_some() {
            Fallibility::Fallible
        } else {
            Fallibility::Infallible
        };
        let WrittenBuild {
            construction,
            constructor,
            builder,
        } = build;
        let Deps {
            siblings,
            parents,
            setters,
        } = deps;

        // The type is kept exactly when one is named: the generated code builds it.
        let (named, implementation) = match implementation {
            Some(WrittenImplementation::One(ty)) => (
                Implementation::Named(implementation_variant(ty.clone())?),
                Some(ty),
            ),
            Some(WrittenImplementation::List(types)) => (implementation_list(types)?, None),
            None => (Implementation::OfField, None),
        };
        let written = WrittenField {
            constructor,
            builder,
            setters,
            fallible,
            asynchrony,
            implementation,
            context: context_type,
            error: error.clone(),
        };
        let naming = variant_naming(&self.named.ident);
        let syntax = field_syntax(self.named.field, self.named.ident.clone(), written);
        let mut dependency = DependencyDeclaration::new(self.named.name.clone(), syntax);
        dependency.lifecycle = lifecycle;
        dependency.execution = execution;
        dependency.fallibility = fallibility;
        dependency.implementation = named;
        dependency.context = context;
        dependency.error = error;
        dependency.variant_naming = naming;
        dependency.construction = construction;
        dependency.shape = type_shape(&self.named.field.ty);
        dependency.written_type = written_type(&self.named.field.ty);
        dependency.prerequisites = siblings;
        dependency.parent_prerequisites = parents;
        Ok(dependency)
    }
}

fn unannotated(name: &DependencyName) -> DomainError {
    AttributeProblem::Unannotated {
        dependency: name.clone(),
    }
    .into()
}

/// A type `implementation` names, by how it is written.
fn implementation_variant(ty: syn::Type) -> Result<Variant<syn::Type>, DomainError> {
    let name = TypeName::new(compact_type_tokens(quote!(#ty)))?;
    Ok(Variant::new(name, ty))
}

fn implementation_list(types: Vec<syn::Type>) -> Result<Implementation<syn::Type>, DomainError> {
    let variants = types
        .into_iter()
        .map(implementation_variant)
        .collect::<Result<_, _>>();
    Ok(Implementation::Listed(variants?))
}

/// Whether the field's name in PascalCase can name a variant of an error enum.
fn variant_naming(ident: &syn::Ident) -> VariantNaming {
    match syn::parse_str::<syn::Ident>(&pascal_case(ident)) {
        Ok(_) => VariantNaming::Identifier,
        Err(_) => VariantNaming::NotAnIdentifier,
    }
}
