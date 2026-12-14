//! Adapter: the value a field's function builds, wrapped into the field's
//! type: in an `Arc`, as its variant of a dispatched type, or both. Plays
//! the role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use crate::adapters::syntax::FieldSyntax;
use crate::domain::Wrapping;

/// `value`, wrapped into the field's type.
pub(super) fn wrapped(value: TokenStream, field: &FieldSyntax, wrapping: Wrapping) -> TokenStream {
    match (wrapping, &field.implementation) {
        // Only the coerced local carries the type's span, where an
        // implementation of another trait is reported; `Arc::new` keeps the
        // macro's span, so clippy does not lint it as the user's code.
        (Wrapping::Arc, Some(implementation)) => {
            let coerced = quote_spanned!(implementation.span()=> __snapfit_implementation);
            quote!({
                let #coerced = ::std::sync::Arc::new(#value);
                #coerced
            })
        }
        (Wrapping::Arc, None) => quote!(::std::sync::Arc::new(#value)),
        (Wrapping::ArcOfVariant, implementation) => {
            let variant = variant(&field.arc_inner, implementation.as_ref(), value);
            quote!(::std::sync::Arc::new(#variant))
        }
        (Wrapping::Variant, implementation) => variant(&field.ty, implementation.as_ref(), value),
        (Wrapping::None, _) => value,
    }
}

/// `<Name>::of(value)`, spanned at the field's `implementation`, so that a
/// type the list holds under two spellings, which `of` cannot choose
/// between, is reported at the field rather than at the container.
fn variant(
    dispatched: &syn::Type,
    implementation: Option<&syn::Type>,
    value: TokenStream,
) -> TokenStream {
    let span = implementation.map_or_else(Span::call_site, Spanned::span);
    quote_spanned!(span=> <#dispatched>::of(#value))
}
