//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::Site;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::Execution;

/// `value`, checked to be `built_type` by a local spanned `at` the call:
/// by a closure in async code, whose body is not async, so that rustc
/// suggests no `.await` inside the user's tokens, and elsewhere by a `let`,
/// only for a field that names its `implementation`.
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
