//! Adapter: the field read so far, which each step of reading adds a part
//! to, and the declaration it builds. Plays the role of its parent.

use derive_new::new;
use quote::quote;

use super::super::build_setting::WrittenBuild;
use super::super::darling_models::DependencyAttrMeta;
use super::super::type_inspector::{quoted_type, type_shape, type_spelling, written_type};
use super::super::type_key::type_key;
use super::deps::Deps;
use super::implementation::WrittenImplementation;
use super::settings::{Settings, read_settings};
use super::written::{WrittenField, field_syntax};
use crate::adapters::syntax::{FieldDeclaration, NamedType, pascal_case, written_allows};
use crate::domain::{
    Accepted, AttributeProblem, DependencyDeclaration, DependencyName, DomainError, DomainErrors,
    Implementation, Lifecycle, TypeName, Variant, VariantNaming,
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

/// The settings a lifecycle attribute writes, read as the field's, with the
/// problems found reading the attribute beside theirs, or every problem
/// they have.
pub(super) fn attribute_settings(
    name: &DependencyName,
    read: Accepted<LifecycleAttribute>,
) -> Result<Accepted<Settings>, DomainErrors> {
    Accepted::beside(read_settings(name, &read.value.meta), read.refused)
}

/// The field, with the parts each step has read.
#[derive(new)]
pub(super) struct FieldBuilder<'a> {
    named: &'a NamedField<'a>,
    #[new(default)]
    pub(super) attribute: Option<LifecycleAttribute>,
    /// The problems found that leave the field readable, such as a setting
    /// written again.
    #[new(default)]
    pub(super) refused: Vec<DomainError>,
}

impl FieldBuilder<'_> {
    /// The declaration, with the problems that leave it readable, or every
    /// problem found: those, then the steps' or the declaration's.
    pub(super) fn finish(
        mut self,
        read: Result<(), DomainErrors>,
    ) -> Result<Accepted<FieldDeclaration>, DomainErrors> {
        let refused = std::mem::take(&mut self.refused);
        Accepted::beside(read.and_then(|()| self.build()), refused)
    }

    /// The declaration, with the problems that leave its settings readable,
    /// or why the field cannot be one: it has no lifecycle attribute, or its
    /// settings do not read.
    fn build(self) -> Result<Accepted<FieldDeclaration>, DomainErrors> {
        let Some(LifecycleAttribute { lifecycle, meta }) = self.attribute else {
            return Err(unannotated(&self.named.name).into());
        };
        let (settings, refused) = read_settings(&self.named.name, &meta)?.into_parts();
        Accepted::of(declaration(self.named, lifecycle, settings), refused)
    }
}

/// The declaration the field's settings make, or why they make none.
fn declaration(
    field: &NamedField<'_>,
    lifecycle: Lifecycle,
    settings: Settings,
) -> Result<FieldDeclaration, DomainErrors> {
    let Settings {
        build,
        deps,
        fallible,
        asynchrony,
        implementation,
        context,
        error,
        ..
    } = settings;
    let (context_type, context) = context.unzip();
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
            Implementation::Named {
                variant: implementation_variant(ty.clone(), field.field)?,
                spelling: type_spelling(&ty),
            },
            Some(ty),
        ),
        Some(WrittenImplementation::List(types)) => {
            (implementation_list(types, field.field)?, None)
        }
        None => (Implementation::OfField, None),
    };
    let error_type = error.clone().map(|ty| named_type(ty, field.field));
    let written = WrittenField {
        constructor,
        builder,
        setters,
        fallible: fallible.word(),
        asynchrony: asynchrony.word(),
        implementation,
        context: context_type,
        error,
    };
    let naming = variant_naming(&field.ident);
    let syntax = field_syntax(field.field, field.ident.clone(), written);
    let mut dependency = DependencyDeclaration::new(field.name.clone(), syntax);
    dependency.lifecycle = lifecycle;
    dependency.execution = asynchrony.into_setting();
    dependency.fallibility = fallible.into_setting();
    dependency.implementation = named;
    dependency.context = context;
    dependency.error = error_type;
    dependency.variant_naming = naming;
    dependency.construction = construction;
    dependency.shape = type_shape(&field.field.ty);
    dependency.written_type = written_type(&field.field.ty);
    dependency.spelling = type_spelling(&field.field.ty);
    dependency.prerequisites = siblings;
    dependency.parent_prerequisites = parents;
    Ok(dependency)
}

fn unannotated(name: &DependencyName) -> DomainError {
    AttributeProblem::Unannotated {
        dependency: name.clone(),
    }
    .into()
}

/// A type `implementation` names, by how it is written.
fn implementation_variant(
    ty: syn::Type,
    field: &syn::Field,
) -> Result<Variant<NamedType>, DomainError> {
    let name = TypeName::new(quoted_type(&ty))?;
    let key = type_key(quote!(#ty));
    Ok(Variant::new(name, key, named_type(ty, field)))
}

fn implementation_list(
    types: Vec<syn::Type>,
    field: &syn::Field,
) -> Result<Implementation<NamedType>, DomainError> {
    let variants = types
        .into_iter()
        .map(|ty| implementation_variant(ty, field))
        .collect::<Result<_, _>>();
    Ok(Implementation::Listed(variants?))
}

/// `ty`, which `field` names, with the field's allows.
fn named_type(ty: syn::Type, field: &syn::Field) -> NamedType {
    NamedType {
        ty,
        allows: written_allows(&field.attrs),
    }
}

/// Whether the field's name in PascalCase can name a variant of an error enum.
fn variant_naming(ident: &syn::Ident) -> VariantNaming {
    match syn::parse_str::<syn::Ident>(&pascal_case(ident)) {
        Ok(_) => VariantNaming::Identifier,
        Err(_) => VariantNaming::NotAnIdentifier,
    }
}
