//! Adapter: one error enum for each transient whose getter reports its
//! failure typed, with its `Display`, `Error` and conversion into
//! `snapfit::BuildError`, and the source of each error type a field names.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use self::sources::{error_into_ident, error_source_ident, error_sources};
use super::deprecation::container_name;
use super::expr::variant_ident;
use super::user_allows::user_allows;
use crate::adapters::syntax::located_at;
use crate::adapters::syntax::{FieldSyntax, Plan, pascal_case};
use crate::domain::{ErrorReport, Step};

mod sources;
#[cfg(test)]
mod tests;

pub(super) fn emit_error_enums(plan: &Plan<'_>) -> TokenStream {
    let enums = plan
        .declaration_order
        .iter()
        .filter_map(|step| error_enum(plan, step));
    let sources = error_sources(plan);
    quote! {
        #(#enums)*
        #sources
    }
}

/// `<Container><Field>Error`, shown at the container but with the macro's
/// own span, where rustc's naming lints do not look.
pub(super) fn error_enum_ident(container: &syn::Ident, field: &syn::Ident) -> syn::Ident {
    format_ident!(
        "{}{}Error",
        container.unraw(),
        pascal_case(field),
        span = located_at(container.span())
    )
}

/// A field of a typed chain, with the error type it names.
struct Variant<'a> {
    field: &'a FieldSyntax,
    error: &'a syn::Type,
}

/// The fields of the step's chain that can fail, each once, the step itself
/// last when it can fail itself, or none when its report is boxed.
fn variants<'a>(step: &'a Step<&'a FieldSyntax>) -> Option<Vec<Variant<'a>>> {
    let ErrorReport::Typed(received) = &step.error_report else {
        return None;
    };
    let own = step.fallibility.is_fallible().then_some(step);
    received
        .iter()
        .map(AsRef::as_ref)
        .chain(own)
        .map(variant)
        .collect()
}

/// Every field of a typed chain names its error, as the policy decided.
fn variant<'a>(step: &'a Step<&'a FieldSyntax>) -> Option<Variant<'a>> {
    let field = &step.syntax;
    let error = field.error.as_ref()?;
    Some(Variant { field, error })
}

fn error_enum(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> Option<TokenStream> {
    let variants = variants(step)?;
    let container = &plan.syntax.ident;
    let name = container_name(plan.syntax);
    let vis = &plan.syntax.vis;
    let runtime = &plan.syntax.runtime;
    let error_enum = error_enum_ident(container, &step.syntax.ident);
    let doc = format!(
        "The field whose build failed while `{}` of `{}` was built, holding that field's own error.",
        step.syntax.ident.unraw(),
        container.unraw()
    );
    let declared = variants.iter().map(declared_variant);
    let sentences = variants
        .iter()
        .map(|variant| sentence_arm(container, variant));
    let sources = variants.iter().map(|variant| source_arm(&name, variant));
    let conversions = variants
        .iter()
        .map(|variant| conversion_arm(&error_enum, &name, variant));

    Some(quote! {
        #[doc = #doc]
        #[derive(::std::fmt::Debug)]
        #[allow(private_interfaces)]
        #vis enum #error_enum {
            #(#declared)*
        }

        impl ::std::fmt::Display for #error_enum {
            fn fmt(&self, __snapfit_formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                match self {
                    #(#sentences)*
                }
            }
        }

        impl ::std::error::Error for #error_enum {
            fn source(&self) -> ::std::option::Option<&(dyn ::std::error::Error + 'static)> {
                match self {
                    #(#sources)*
                }
            }
        }

        impl ::std::convert::From<#error_enum> for #runtime::BuildError {
            fn from(__snapfit_error: #error_enum) -> Self {
                match __snapfit_error {
                    #(#conversions)*
                }
            }
        }
    })
}

fn declared_variant(variant: &Variant<'_>) -> TokenStream {
    let ident = variant_ident(&variant.field.ident);
    let ty = variant.error;
    let doc = format!(
        "`{}` failed to build, with this error.",
        variant.field.ident.unraw()
    );
    let allows = user_allows(variant.field);
    quote! {
        #[doc = #doc]
        #allows
        #ident(#ty),
    }
}

/// The sentence of `snapfit::BuildError`.
fn sentence_arm(container: &syn::Ident, variant: &Variant<'_>) -> TokenStream {
    let ident = variant_ident(&variant.field.ident);
    let sentence = format!(
        "snapfit could not build the field `{}` of `{}`",
        variant.field.ident.unraw(),
        container.unraw()
    );
    quote!(Self::#ident(_) => __snapfit_formatter.write_str(#sentence),)
}

fn source_arm(container: &syn::Ident, variant: &Variant<'_>) -> TokenStream {
    let ident = variant_ident(&variant.field.ident);
    let function = error_source_ident(&variant.field.ident);
    quote!(Self::#ident(__snapfit_error) => ::std::option::Option::Some(#container::#function(__snapfit_error)),)
}

/// A `BuildError` naming the variant's field, whose source is the field's
/// own error.
fn conversion_arm(
    error_enum: &syn::Ident,
    container: &syn::Ident,
    variant: &Variant<'_>,
) -> TokenStream {
    let ident = variant_ident(&variant.field.ident);
    let function = error_into_ident(&variant.field.ident);
    quote!(#error_enum::#ident(__snapfit_error) => #container::#function(__snapfit_error),)
}
