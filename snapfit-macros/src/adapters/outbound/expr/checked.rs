//! Adapter: a value checked to be the type its call should build. Plays the
//! role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};

use super::super::deprecation::container_name;
use super::super::hidden_functions::hidden_function_ident;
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
    let checked = quote_spanned!(at=> __snapfit_checked);
    let typed = match step.check(site.body) {
        Check::Assigned => assigned(&quote!(let #checked: #built_type;), &local, at),
        Check::AssignedInClosure => {
            let assigned = assigned(&quote!(let #checked: #built_type;), &local, at);
            quote!((|| #assigned)())
        }
        Check::AssignedThroughHiddenFunction => {
            let assigned = assigned(&typed_through_hidden_function(step, at, site), &local, at);
            quote!((|| #assigned)())
        }
        Check::Nothing => return value,
    };
    quote!({
        let #local = #value;
        #typed
    })
}

/// `local`, assigned by a destructuring assignment to `__snapfit_checked`,
/// declared by `declaration`, every use of which is spanned `at` the call,
/// for which rustc 1.97 and 1.85 suggest no edit, such as an `.expect`
/// written after `#[container]` or inside the user's type, or a `?`.
fn assigned(declaration: &TokenStream, local: &TokenStream, at: Span) -> TokenStream {
    let checked = quote_spanned!(at=> __snapfit_checked);
    quote!({
        #declaration
        (#checked,) = (#local,);
        #checked
    })
}

/// The declaration of `__snapfit_checked`, spanned `at` the call, with no
/// type written, followed by a branch that never runs, which passes the
/// container's hidden function a reference to a value of the type its
/// signature writes, assigns that value to the local and returns it from
/// the closure the check runs in. The local's type is then known before the
/// assignment that checks the value, written once, in the function's
/// signature, with every lifetime inferred as it would be for the type
/// written here, and the local is still assigned once on the path that runs.
fn typed_through_hidden_function(
    step: &Step<&FieldSyntax>,
    at: Span,
    site: Site<'_>,
) -> TokenStream {
    let checked = quote_spanned!(at=> __snapfit_checked);
    let container = container_name(site.container);
    let function = hidden_function_ident(&step.syntax.ident);
    let never = quote_spanned!(Span::mixed_site()=> __snapfit_never);
    quote!(
        let #checked;
        if let ::core::option::Option::Some(#never) = ::core::option::Option::None {
            #container::#function(&#never);
            #checked = #never;
            return #checked;
        }
    )
}
