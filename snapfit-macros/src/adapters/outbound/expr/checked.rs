//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::Site;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Check, Step};

/// `value`, checked to be `built_type` through a local spanned `at` the
/// call, as its step says for code that is `site.body`.
pub(super) fn checked(
    value: TokenStream,
    built_type: Option<&syn::Type>,
    step: &Step<&FieldSyntax>,
    at: Span,
    site: Site<'_>,
) -> TokenStream {
    let Some(built_type) = built_type else {
        return value;
    };
    let local = quote_spanned!(at=> __snapfit_unchecked);
    let typed = match step.check(site.body) {
        Check::Closure => quote!((|| -> #built_type { #local })()),
        Check::Assigned => assigned(built_type, &local, at),
        Check::AssignedInClosure => {
            let assigned = assigned(built_type, &local, at);
            quote!((|| #assigned)())
        }
        Check::Nothing => return value,
    };
    quote!({
        let #local = #value;
        #typed
    })
}

/// `local`, assigned by a destructuring assignment to a local of
/// `built_type`, every use of which is spanned `at` the call, for which
/// rustc 1.97 and 1.85 suggest no edit, such as an `.expect` written after
/// `#[container]`.
fn assigned(built_type: &syn::Type, local: &TokenStream, at: Span) -> TokenStream {
    let checked = quote_spanned!(at=> __snapfit_checked);
    quote!({
        let #checked: #built_type;
        (#checked,) = (#local,);
        #checked
    })
}
