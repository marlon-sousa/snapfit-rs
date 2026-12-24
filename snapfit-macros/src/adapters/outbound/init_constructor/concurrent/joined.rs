//! Adapter: what a concurrent build joins for each singleton, its build and
//! the handle on its value, and the names they and the value are bound to.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use crate::adapters::outbound::expr::local_ident;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Sharing, Step};

/// What the container joins for a singleton: its build, and its handle when
/// it is shared, which also keeps the build running when no other build
/// waits for it any longer.
pub(super) fn joined_futures(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> TokenStream {
    let future = build_ident(step);
    match plan.sharing(step) {
        Sharing::Shared => {
            let handle = handle_ident(step);
            quote!(#future, #handle)
        }
        Sharing::Alone => quote!(#future),
    }
}

/// What `joined_futures` give: a build that has a handle gives `()`, and its
/// handle the value.
pub(super) fn joined_outputs(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> TokenStream {
    let local = local(step);
    match plan.sharing(step) {
        Sharing::Shared => quote!((), #local),
        Sharing::Alone => quote!(#local),
    }
}

/// The local a singleton is bound to once built, as a sequential build binds it.
pub(super) fn local(step: &Step<&FieldSyntax>) -> syn::Ident {
    local_ident(&step.syntax.ident)
}

/// The future that builds a singleton. Its name has the macro's own
/// hygiene, so that it never clashes with a local named after a field.
pub(super) fn build_ident(step: &Step<&FieldSyntax>) -> syn::Ident {
    format_ident!(
        "__snapfit_build_{}",
        step.syntax.ident.unraw(),
        span = Span::mixed_site()
    )
}

/// The shared handle that gives a singleton's value to the builds that read
/// it, named with the macro's own hygiene as its future is.
pub(super) fn handle_ident(step: &Step<&FieldSyntax>) -> syn::Ident {
    format_ident!(
        "__snapfit_handle_{}",
        step.syntax.ident.unraw(),
        span = Span::mixed_site()
    )
}
