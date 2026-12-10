//! Adapter: the value of a fallible field, taken out of the `Result` that
//! builds it, and the name of its variant in an error enum.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;

use super::{ErrorTarget, Site};
use crate::adapters::outbound::draining::stop_ident;
use crate::adapters::outbound::spanned::spanned_runtime;
use crate::adapters::syntax::{FieldSyntax, pascal_case};
use crate::domain::{FreshValues, Step};

/// The value of the `Result` that `built` returns, or the return of its
/// error, boxed into `snapfit::BuildError` or held by the field's variant of
/// the getter's error enum, and kept by the getter's `Draining` when it drains.
// Every check here is spanned at the `fallible` word, with each local bound
// at the span it is used with, or rustc reports at `#[container]`, or cannot
// resolve a local when the word and `#[container]` have different hygiene.
pub(super) fn value(built: TokenStream, step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let field = &step.syntax;
    let span = field.fallible.as_ref().unwrap_or(&field.ident).span();
    let runtime = spanned_runtime(&site.container.runtime, span);
    let built_local = quote_spanned!(span=> __snapfit_built);
    let value = quote_spanned!(span=> __snapfit_value);
    let error_local = quote_spanned!(span=> __snapfit_error);
    let (taken, failure) = match site.errors {
        ErrorTarget::Boxed => {
            let container = site.container.ident.unraw().to_string();
            let name = field.ident.unraw().to_string();
            (
                quote_spanned! {span=>
                    #runtime::__private::BuildResult::into_build_result(#built_local, #container, #name)
                },
                quote!(::std::convert::From::from(#error_local)),
            )
        }
        ErrorTarget::Typed(error_enum) => {
            let variant = variant_ident(&field.ident);
            (
                built_local.clone(),
                quote_spanned!(span=> #error_enum::#variant(#error_local)),
            )
        }
    };
    let failure = match site.fresh {
        FreshValues::Drained => {
            let stop = stop_ident();
            quote!(#stop.fail(#failure))
        }
        FreshValues::OneAfterAnother | FreshValues::Joined => failure,
    };
    let pinned = field
        .error
        .as_ref()
        .map(|error| pinned_error(&built_local, &runtime, error, span));
    quote!(match {
        let #built_local = #built;
        #pinned
        #taken
    } {
        ::std::result::Result::Ok(#value) => #value,
        ::std::result::Result::Err(#error_local) => {
            return ::std::result::Result::Err(#failure)
        }
    })
}

/// `built`, as the `Result` it must be, with the error type the field names.
fn pinned_error(
    built_local: &TokenStream,
    runtime: &TokenStream,
    error: &syn::Type,
    span: Span,
) -> TokenStream {
    quote_spanned! {span=>
        let #built_local: ::std::result::Result<_, #error> =
            #runtime::__private::TypedBuildResult::into_result(#built_local);
    }
}

/// The field's name in PascalCase, which names its variant of an error enum.
pub(in crate::adapters::outbound) fn variant_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("{}", pascal_case(field))
}
