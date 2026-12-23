//! Adapter: the user's own syntax, which the inbound adapter puts in the
//! declaration and the outbound adapter writes back out.

mod attributes;
mod container_paths;
mod crate_setting;
mod settings;
mod spans;
mod words;

pub(crate) use attributes::{
    FieldAttribute, attribute_arguments, attribute_word, is_dispatch_attribute,
    is_snapfit_attribute, is_static_dispatch_attribute, is_user_attribute,
};
pub(crate) use container_paths::ContainerPaths;
pub(crate) use crate_setting::readable_crate_path;
pub(crate) use settings::{
    entries, next_raw_token, reads_to_its_end, setting_path, settings, type_value, values_listed,
};
pub(crate) use spans::{borrowed_name, located_at, located_name};
pub(crate) use words::{ident_word, is_word};

use derive_new::new;
use heck::ToUpperCamelCase;
use syn::ext::IdentExt;

use crate::domain::{
    ConstructionPlan, ContainerDeclaration, DependencyDeclaration, DispatchAttribute,
    DispatchExtension, DispatchPlan, DispatchedTypeDeclaration, DispatchedTypeFallback,
    DispatchedTypePlan,
};

mod conditional;
mod lint_levels;

pub(crate) use conditional::{conditional_part, is_cfg_or_cfg_attr, is_conditional};
pub(crate) use lint_levels::{deprecation_allows, is_deprecated, kept_allows, written_allows};

/// The container struct, apart from its fields.
#[derive(Debug, Clone)]
pub(crate) struct ContainerSyntax {
    pub(crate) ident: syn::Ident,
    pub(crate) vis: syn::Visibility,
    pub(crate) attrs: Vec<syn::Attribute>,
    /// The function of `leaf_build = constructor(...)` as the user wrote it.
    pub(crate) leaf_constructor: Option<syn::Ident>,
    /// The path to snapfit's runtime crate, `crate = <path>` or `::snapfit`.
    pub(crate) runtime: syn::Path,
}

/// One field, without snapfit's own attributes.
#[derive(Debug, Clone)]
pub(crate) struct FieldSyntax {
    pub(crate) ident: syn::Ident,
    pub(crate) ty: syn::Type,
    /// `T` when the field's type is `Arc<T>`, otherwise the field's type.
    pub(crate) arc_inner: syn::Type,
    /// The function of `build = constructor(...)` as the user wrote it.
    pub(crate) constructor: Option<syn::Ident>,
    /// The functions of `build = builder`, when the field says it.
    pub(crate) builder: Option<BuilderSyntax>,
    /// The setter each sibling entry of `deps` is passed to, in order, as
    /// shown inside the attribute: its label, or a name borrowed from the
    /// entry's word.
    pub(crate) setters: Vec<syn::Ident>,
    /// The `fallible` word of `fallible = true`, where the field's error is
    /// wrapped, so that a builder that returns a plain value is reported there.
    pub(crate) fallible: Option<syn::Ident>,
    /// The `async` word of `async = true`, where the build is awaited, so
    /// that what builds the field and is no future is reported there.
    pub(crate) asynchrony: Option<syn::Ident>,
    /// The type of `implementation = ...`, which the container builds for a
    /// field typed `Arc<dyn Trait>`.
    pub(crate) implementation: Option<syn::Type>,
    /// The type of `context = ...` as written, which the field's getter takes.
    pub(crate) context: Option<syn::Type>,
    /// The type of `error = ...` as written, which what builds the field returns.
    pub(crate) error: Option<syn::Type>,
    pub(crate) vis: syn::Visibility,
    pub(crate) attrs: Vec<syn::Attribute>,
}

/// The functions a builder chain starts and finishes with, as the user wrote
/// them in `builder(start = ..., finish = ...)`, or borrowing the `builder`
/// word for the ones left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BuilderSyntax {
    pub(crate) start: syn::Ident,
    pub(crate) finish: syn::Ident,
}

/// A type a field, or a list of the container, names, with the allows of
/// the field, which hold where snapfit writes that type outside what it
/// writes for the field alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NamedType {
    pub(crate) ty: syn::Type,
    pub(crate) allows: Vec<syn::Meta>,
}

/// `static_dispatch_for(<Trait> as <Name>)`, as the user wrote it.
#[derive(Debug, Clone)]
pub(crate) struct DispatchSyntax {
    pub(crate) trait_path: syn::Path,
    pub(crate) name: syn::Ident,
}

/// A dispatched trait, and what its impls and checks take from it.
#[derive(Debug, Clone)]
pub(crate) struct TraitSyntax {
    /// The trait as written, except that the angle brackets of its
    /// parameters are shown around the whole of it, and that it always has a
    /// colon after them, which may have no supertrait after it.
    pub(crate) item: syn::ItemTrait,
    /// The traits its supertraits name, without `?Sized` or lifetimes.
    pub(crate) supertraits: Vec<syn::TraitBound>,
    /// The allows its impls and checks keep, from `kept_allows`.
    pub(crate) allows: Vec<syn::Meta>,
    /// The path to snapfit's runtime crate, `crate = <path>` or `::snapfit`.
    pub(crate) runtime: syn::Path,
}

pub(crate) type Declaration =
    ContainerDeclaration<ContainerSyntax, FieldSyntax, DispatchSyntax, NamedType>;
pub(crate) type DispatchDeclaration =
    DispatchAttribute<TraitSyntax, syn::TraitItemFn, syn::TraitItemType>;
pub(crate) type TraitPlan<'a> =
    DispatchPlan<&'a TraitSyntax, &'a syn::TraitItemFn, &'a syn::TraitItemType>;
pub(crate) type FieldDeclaration = DependencyDeclaration<FieldSyntax, NamedType>;
pub(crate) type Plan<'a> =
    ConstructionPlan<&'a ContainerSyntax, &'a FieldSyntax, DispatchSyntax, NamedType>;
pub(crate) type DispatchedTypeSyntax = DispatchedTypePlan<DispatchSyntax, NamedType>;
pub(crate) type DispatchedTypeFallbackSyntax = DispatchedTypeFallback<DispatchSyntax, NamedType>;
pub(crate) type DispatchedTypeDeclarationSyntax = DispatchedTypeDeclaration<DispatchSyntax>;
pub(crate) type DispatchExtensionSyntax = DispatchExtension<NamedType>;

/// What of a struct can be read, each part on its own, for the aliases a
/// refused container still writes.
#[derive(new, Debug)]
pub(crate) struct ReadableParts {
    pub(crate) declarations: Vec<DispatchedTypeDeclarationSyntax>,
    pub(crate) extensions: Vec<DispatchExtensionSyntax>,
    pub(crate) fields: Vec<FieldDeclaration>,
}

/// The type inside the invisible group a `macro_rules!` puts around `$t:ty`,
/// or inside parentheses.
pub(crate) fn unwrapped(ty: &syn::Type) -> &syn::Type {
    match ty {
        syn::Type::Group(group) => unwrapped(&group.elem),
        syn::Type::Paren(paren) => unwrapped(&paren.elem),
        _ => ty,
    }
}

pub(crate) fn is_bare_self(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(path) if path.qself.is_none() && path.path.is_ident("Self"))
}

#[cfg(test)]
mod tests;

/// The field's name in PascalCase, without `r#`, as generated names write it.
pub(crate) fn pascal_case(field: &syn::Ident) -> String {
    field.unraw().to_string().to_upper_camel_case()
}
