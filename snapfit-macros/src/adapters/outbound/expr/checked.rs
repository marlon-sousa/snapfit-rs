//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::Site;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::Execution;

/// `value`, checked to be the type `built_type` names, so that a value of
/// another type, such as the future an `async fn` returns, is reported
/// once, at the field, by a local spanned `at` the call, and the type it is
/// wrapped into, such as a trait object, is never inferred from it. In an
/// `async fn`, the check is the return of a closure called where it is
/// written, whose body is no `async fn`, so that rustc 1.97 suggests no
/// `.await` inside the user's tokens. Elsewhere it is a `let` that names
/// the type, and only for a field that names its `implementation`: rustc
/// infers the type of any other from the field's, and reports a value of
/// another type at the call already.
pub(super) fn checked(
    value: TokenStream,
    built_type: Option<&syn::Type>,
    field: &FieldSyntax,
    at: Span,
    site: Site<'_>,
) -> TokenStream {
    let Some(built_type) = built_type else {
        return value;
    };
    let local = quote_spanned!(at=> __snapfit_unchecked);
    let typed = match (site.body, &field.implementation) {
        (Execution::Async, _) => quote!((|| -> #built_type { #local })()),
        (Execution::Sync, Some(_)) => quote!({
            let __snapfit_checked: #built_type = #local;
            __snapfit_checked
        }),
        (Execution::Sync, None) => return value,
    };
    quote!({
        let #local = #value;
        #typed
    })
}
