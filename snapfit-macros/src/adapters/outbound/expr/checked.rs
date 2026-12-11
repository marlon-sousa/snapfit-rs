//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::Site;
use crate::domain::Execution;

/// `value`, checked to be `built_type` by a destructuring assignment to a
/// local of that type, every use of which is spanned `at` the call, for which
/// rustc 1.97 and 1.85 suggest no edit, such as an `.expect` written after
/// `#[container]` or inside the user's type. Every place that builds the value,
/// a sync getter and an async one alike, checks it this way, so that rustc
/// merges their reports into one. In async code the check sits in a closure,
/// whose body is not async, so that rustc 1.97 suggests no `.await` inside the
/// user's tokens. A factory's value, which its trait checks, and
/// `Default::default()`'s, which is always its type, are left as they are.
pub(super) fn checked(
    value: TokenStream,
    built_type: Option<&syn::Type>,
    at: Span,
    site: Site<'_>,
) -> TokenStream {
    let Some(built_type) = built_type else {
        return value;
    };
    let local = quote_spanned!(at=> __snapfit_unchecked);
    let assigned = assigned(built_type, &local, at);
    let typed = match site.body {
        Execution::Sync => assigned,
        Execution::Async => quote_spanned!(at=> (|| #assigned)()),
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
