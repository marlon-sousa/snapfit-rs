//! Adapter: two functions for each field that names an error, giving it as
//! the `source()` of the error enums it is a variant of, and converting it
//! into `snapfit::BuildError`.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use crate::adapters::outbound::deprecation::container_name;
use crate::adapters::outbound::spanned::spanned_runtime;
use crate::adapters::outbound::user_allows::user_allows;
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax, Plan};

/// The container's error functions, in one `impl` block, or nothing when
/// no field names an error.
pub(super) fn error_sources(plan: &Plan<'_>) -> Option<TokenStream> {
    let functions = plan
        .declaration_order
        .iter()
        .filter_map(|step| error_functions(plan.syntax, step.syntax))
        .collect::<Vec<_>>();
    let container = container_name(plan.syntax);
    (!functions.is_empty()).then(|| {
        quote! {
            impl #container {
                #(#functions)*
            }
        }
    })
}

/// One function for each use of the field's error, each spanned at the type
/// the field names, so that an error type that is not
/// `Error + Send + Sync + 'static` is reported there, by each function
/// once, however many enums hold it, and even when none does.
fn error_functions(container: &ContainerSyntax, field: &FieldSyntax) -> Option<TokenStream> {
    let ty = field.error.as_ref()?;
    let span = ty.span();
    let source = error_source_ident(&field.ident);
    let into = error_into_ident(&field.ident);
    let runtime = spanned_runtime(&container.runtime, span);
    let error = quote_spanned!(span=> __snapfit_error);
    let never = quote_spanned!(span=> __snapfit_never);
    let container = container.ident.unraw().to_string();
    let name = field.ident.unraw().to_string();
    let allows = user_allows(field);
    let body = quote_spanned! {span=>
        match #runtime::__private::BuildResult::into_build_result(
            ::std::result::Result::<::std::convert::Infallible, #ty>::Err(#error),
            #container,
            #name,
        ) {
            ::std::result::Result::Ok(#never) => match #never {},
            ::std::result::Result::Err(#error) => #error,
        }
    };
    Some(quote! {
        #[doc(hidden)]
        #allows
        fn #source(
            #error: &#ty,
        ) -> &(dyn ::std::error::Error + ::std::marker::Send + ::std::marker::Sync + 'static) {
            #error
        }
        #[doc(hidden)]
        #allows
        fn #into(#error: #ty) -> #runtime::BuildError {
            #body
        }
    })
}

pub(super) fn error_source_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!(
        "__snapfit_error_source_{}",
        field.unraw(),
        span = Span::call_site()
    )
}

pub(super) fn error_into_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!(
        "__snapfit_error_into_{}",
        field.unraw(),
        span = Span::call_site()
    )
}
