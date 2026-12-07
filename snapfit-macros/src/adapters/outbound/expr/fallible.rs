//! Adapter: the value of a fallible field, taken out of the `Result` that
//! builds it, and the name of its variant in an error enum.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;

use super::{ErrorTarget, Site};
use crate::adapters::outbound::spanned::spanned_runtime;
use crate::adapters::syntax::{FieldSyntax, pascal_case};
use crate::domain::Step;

/// The value of the `Result` that `built` returns, or the return of its
/// error: wrapped into `snapfit::BuildError`, or held as it is by the
/// field's variant of the getter's error enum. Only the call that takes the
/// `Result` and the value are spanned at the field's `fallible` word, where
/// a `built` that is no `Result`, or holds a value of the wrong type, is
/// reported. Each local is bound with the span it is used with, so that it
/// resolves when the word and `#[container]` have different hygiene.
/// A `match` stands where a `?` could, so that a value of the wrong type is
/// reported as mismatched types, not against a `?` the user never wrote.
pub(super) fn value(built: TokenStream, step: &Step<FieldSyntax>, site: Site<'_>) -> TokenStream {
    let field = &step.syntax;
    let span = field.fallible.as_ref().unwrap_or(&field.ident).span();
    let runtime = spanned_runtime(&site.container.runtime, span);
    let built_local = quote_spanned!(span=> __snapfit_built);
    let value = quote_spanned!(span=> __snapfit_value);
    let (taken, failure) = match site.errors {
        ErrorTarget::Boxed => {
            let container = site.container.ident.unraw().to_string();
            let name = field.ident.unraw().to_string();
            (
                quote_spanned! {span=>
                    #runtime::__private::BuildResult::into_build_result(#built_local, #container, #name)
                },
                quote!(::std::convert::From::from(__snapfit_error)),
            )
        }
        ErrorTarget::Typed(error_enum) => {
            let variant = variant_ident(&field.ident);
            (
                quote_spanned! {span=>
                    #runtime::__private::BuildResult::into_result(#built_local)
                },
                quote!(#error_enum::#variant(__snapfit_error)),
            )
        }
    };
    quote!(match {
        let #built_local = #built;
        #taken
    } {
        ::std::result::Result::Ok(#value) => #value,
        ::std::result::Result::Err(__snapfit_error) => {
            return ::std::result::Result::Err(#failure)
        }
    })
}

/// The field's name in PascalCase, which names its variant of an error enum.
pub(in crate::adapters::outbound) fn variant_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("{}", pascal_case(field))
}
