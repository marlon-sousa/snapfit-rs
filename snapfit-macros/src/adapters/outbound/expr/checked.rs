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
    let declared = quote!(let #checked: #built_type;);
    let typed = match step.check(site.body) {
        Check::Assigned => assigned(&declared, &checked, &local),
        Check::AssignedInClosure => {
            let assigned = assigned(&declared, &checked, &local);
            quote!((|| #assigned)())
        }
        Check::AssignedThroughHiddenFunction => {
            let declaration = typed_through_hidden_function(&checked, step, site);
            let assigned = assigned(&declaration, &checked, &local);
            quote!((|| #assigned)())
        }
        Check::Nothing => return value,
    };
    quote!({
        let #local = #value;
        #typed
    })
}

/// `local`, assigned by a destructuring assignment to `checked`, declared
/// by `declaration`, for which rustc 1.97 and 1.85 suggest no edit, such as
/// an `.expect` written after `#[container]` or inside the user's type, or a
/// `?`.
fn assigned(declaration: &TokenStream, checked: &TokenStream, local: &TokenStream) -> TokenStream {
    quote!({
        #declaration
        (#checked,) = (#local,);
        #checked
    })
}

/// The untyped declaration of `checked`, typed by a branch that never runs,
/// which passes the container's hidden function a reference to a value of
/// its type.
fn typed_through_hidden_function(
    checked: &TokenStream,
    step: &Step<&FieldSyntax>,
    site: Site<'_>,
) -> TokenStream {
    let container = container_name(site.container);
    let function = hidden_function_ident(&step.syntax.ident);
    let never = quote_spanned!(Span::mixed_site()=> __snapfit_never);
    quote!(
        let #checked;
        if let ::std::option::Option::Some(#never) = ::std::option::Option::None {
            #container::#function(&#never);
            #checked = #never;
            return #checked;
        }
    )
}
