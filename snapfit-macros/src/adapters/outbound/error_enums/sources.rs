//! Adapter: one function for each field that names an error, giving it as
//! the `source()` of the error enums it is a variant of.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use crate::adapters::syntax::{FieldSyntax, Plan};

/// The container's source functions, in one `impl` block, or nothing when
/// no field names an error.
pub(super) fn error_sources(plan: &Plan) -> Option<TokenStream> {
    let sources = plan
        .declaration_order
        .iter()
        .filter_map(|step| error_source(&step.syntax))
        .collect::<Vec<_>>();
    let container = &plan.syntax.ident;
    (!sources.is_empty()).then(|| {
        quote! {
            impl #container {
                #(#sources)*
            }
        }
    })
}

/// The field's error as the `source()` of the enums it is a variant of:
/// one function for each field that names an error, so that an error type
/// that is not `Error + Send + Sync + 'static` is reported once, at the type
/// the field names, however many enums hold it, and even when none does.
fn error_source(field: &FieldSyntax) -> Option<TokenStream> {
    let ty = field.error.as_ref()?;
    let function = error_source_ident(&field.ident);
    let error = quote_spanned!(ty.span()=> error);
    Some(quote! {
        #[doc(hidden)]
        #[allow(dead_code)]
        fn #function(
            error: &#ty,
        ) -> &(dyn ::std::error::Error + ::std::marker::Send + ::std::marker::Sync + 'static) {
            #error
        }
    })
}

pub(super) fn error_source_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("__snapfit_error_source_{}", field.unraw())
}
