//! Adapter: the compiler errors for every problem found, each underlining
//! the field it is about, and the struct kept as written when expansion fails.

use proc_macro2::{Span, TokenStream};
use quote::ToTokens;
use syn::ext::IdentExt;

use crate::adapters::syntax::{
    ContainerPaths, FieldAttribute, attribute_arguments, attribute_word, is_dispatch_attribute,
    is_snapfit_attribute, is_user_attribute, settings,
};
use crate::domain::{DomainError, DomainErrors, SettingPlace};

mod trait_origins;

#[cfg(test)]
mod tests;

pub(crate) use trait_origins::TraitOrigins;

/// The tokens a diagnostic underlines: a setting of the container's or of a
/// field's attribute, one of a field's several lifecycle attributes or a
/// setting of it, a field's snapfit attribute, or its name when it has none,
/// a dispatch attribute of the container, and the container's name for the
/// rest.
#[derive(Debug, Clone)]
pub(crate) struct Origins {
    container: Span,
    /// Each setting of `#[container(...)]`, in order, so that a setting's
    /// position finds it.
    settings: Vec<TokenStream>,
    fields: Vec<FieldOrigin>,
    /// Every `static_dispatch_for` and `extend_static_dispatch`, in order, so
    /// that an attribute's position finds it. The inbound adapter counts
    /// positions over the same `is_dispatch_attribute`, so every position it
    /// gives is found here.
    dispatch_attributes: Vec<TokenStream>,
}

#[derive(Debug, Clone)]
struct FieldOrigin {
    name: String,
    tokens: TokenStream,
    /// Each setting of the field's snapfit attribute, in order.
    settings: Vec<TokenStream>,
    /// Each `#[singleton]` and `#[transient]` of the field, in order, so
    /// that a lifecycle attribute's position finds it. The inbound adapter
    /// counts positions over the same `attribute_word`.
    lifecycles: Vec<AttributeOrigin>,
}

/// One attribute of a field, and each of its settings, in order.
#[derive(Debug, Clone)]
struct AttributeOrigin {
    tokens: TokenStream,
    settings: Vec<TokenStream>,
}

impl Origins {
    pub(crate) fn new(args: &TokenStream, item: &syn::ItemStruct) -> Self {
        Self {
            container: item.ident.span(),
            settings: settings(args),
            fields: item.fields.iter().filter_map(FieldOrigin::of).collect(),
            dispatch_attributes: item
                .attrs
                .iter()
                .filter(|attr| is_dispatch_attribute(attr))
                .map(ToTokens::to_token_stream)
                .collect(),
        }
    }

    /// One `compile_error!` per problem, in the order they were found.
    pub(crate) fn compile_errors(&self, errors: &DomainErrors) -> TokenStream {
        errors
            .iter()
            .map(|error| self.error_for(error).to_compile_error())
            .collect()
    }

    fn error_for(&self, error: &DomainError) -> syn::Error {
        let attribute = error
            .attribute_position()
            .and_then(|position| self.dispatch_attributes.get(position.0));
        if let Some(attribute) = attribute {
            return syn::Error::new_spanned(attribute, error);
        }
        let field = error
            .subject()
            .and_then(|name| self.fields.iter().find(|field| field.name == name.as_str()));
        let setting = error
            .setting_place()
            .and_then(|place| self.setting_at(field, place));
        if let Some(setting) = setting {
            return syn::Error::new_spanned(&setting, error);
        }
        match field {
            Some(field) => syn::Error::new_spanned(&field.tokens, error),
            None => syn::Error::new(self.container, error),
        }
    }

    /// The setting at `place`: of the container's attribute, of the
    /// attribute of `field`, the field the error is about, or inside the
    /// container's `field_defaults`; or one of `field`'s lifecycle
    /// attributes, or a setting of it.
    fn setting_at(&self, field: Option<&FieldOrigin>, place: SettingPlace) -> Option<TokenStream> {
        match place {
            SettingPlace::Container(position) => self.settings.get(position.0).cloned(),
            SettingPlace::Field(position) => field?.settings.get(position.0).cloned(),
            SettingPlace::Lifecycle { attribute, setting } => {
                let attribute = field?.lifecycles.get(attribute.0)?;
                match setting {
                    Some(setting) => attribute.settings.get(setting.0).cloned(),
                    None => Some(attribute.tokens.clone()),
                }
            }
            SettingPlace::FieldDefaults { outer, inner } => {
                let list =
                    syn::parse2::<syn::MetaList>(self.settings.get(outer?.0)?.clone()).ok()?;
                settings(&list.tokens).into_iter().nth(inner.0)
            }
        }
    }
}

impl FieldOrigin {
    fn of(field: &syn::Field) -> Option<Self> {
        let ident = field.ident.as_ref()?;
        let attribute = field.attrs.iter().find(|attr| is_snapfit_attribute(attr));
        let tokens = attribute.map_or_else(|| ident.to_token_stream(), ToTokens::to_token_stream);
        let settings = attribute.map(attribute_settings).unwrap_or_default();
        Some(Self {
            name: ident.unraw().to_string(),
            tokens,
            settings,
            lifecycles: field.attrs.iter().filter_map(lifecycle_origin).collect(),
        })
    }
}

/// A `#[singleton]` or `#[transient]`, with its settings.
fn lifecycle_origin(attribute: &syn::Attribute) -> Option<AttributeOrigin> {
    match attribute_word(attribute)? {
        FieldAttribute::Singleton | FieldAttribute::Transient => Some(AttributeOrigin {
            // The attribute's own words, without its `#[...]`, which a macro
            // may write with the same span for every attribute it adds.
            tokens: attribute.meta.to_token_stream(),
            settings: attribute_settings(attribute),
        }),
        FieldAttribute::Dispatch => None,
    }
}

/// The settings between the attribute's parentheses, none when it has none.
fn attribute_settings(attribute: &syn::Attribute) -> Vec<TokenStream> {
    settings(&attribute_arguments(attribute))
}

/// The struct without snapfit's attributes, so that a failed expansion shows
/// the real errors instead of follow-on ones: "cannot find attribute", or
/// those of a second `#[container]`, which would expand the struct again and
/// find its fields without their attributes.
pub(crate) fn fallback_struct(item: &syn::ItemStruct, containers: &ContainerPaths) -> TokenStream {
    let mut item = item.clone();
    item.attrs.retain(|attr| is_kept(attr, containers));
    for field in &mut item.fields {
        field.attrs.retain(|attr| is_user_attribute(&attr));
    }
    item.to_token_stream()
}

fn is_kept(attr: &syn::Attribute, containers: &ContainerPaths) -> bool {
    !is_dispatch_attribute(attr) && !containers.reach(attr)
}
