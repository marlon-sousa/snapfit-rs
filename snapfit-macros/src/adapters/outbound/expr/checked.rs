//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::Site;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Check, Step};

/// `value`, checked to be `built_type` by a local spanned `at` the call, as
/// its step says for code that is `site.body`.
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
        Check::Let => quote!({
            let __snapfit_checked: #built_type = #local;
            __snapfit_checked
        }),
        Check::Nothing => return value,
    };
    quote!({
        let #local = #value;
        #typed
    })
}
