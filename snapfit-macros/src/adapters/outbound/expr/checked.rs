//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::Site;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::Execution;

/// `value`, checked to be `built_type` through a local spanned `at` the
/// call. For a field that names its `implementation`, the check is a
/// destructuring assignment to a local of that type, every use of which is
/// spanned `at` the call, for which rustc 1.97 and 1.85 suggest no edit,
/// such as an `.expect` written after `#[container]`. In async code the check
/// sits in a closure, whose body is not async, so that rustc 1.97 suggests no
/// `.await` inside the user's tokens; there a field without `implementation`
/// is checked as the closure's return, as its sync getter's return is, so
/// that rustc merges the two reports into one. Elsewhere only a field that
/// names its `implementation` is checked.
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
        (Execution::Sync, None) => return value,
        (Execution::Sync, Some(_)) => assigned(built_type, &local, at),
        (Execution::Async, None) => quote!((|| -> #built_type { #local })()),
        (Execution::Async, Some(_)) => {
            let assigned = assigned(built_type, &local, at);
            quote!((|| #assigned)())
        }
    };
    quote!({
        let #local = #value;
        #typed
    })
}

/// `local`, assigned by a destructuring assignment to a local of
/// `built_type`, every use of which is spanned `at` the call.
fn assigned(built_type: &syn::Type, local: &TokenStream, at: Span) -> TokenStream {
    let checked = quote_spanned!(at=> __snapfit_checked);
    quote!({
        let #checked: #built_type;
        (#checked,) = (#local,);
        #checked
    })
}
