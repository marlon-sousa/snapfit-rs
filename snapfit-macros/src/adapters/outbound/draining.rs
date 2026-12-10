//! Adapter: the names a draining build shares, whether it builds the
//! container's singletons concurrently or a transient's joined fresh values,
//! and its stop check.

use proc_macro2::{Span, TokenStream};
use quote::quote;

/// The `Draining` of a concurrent build, or of a getter or a provider's
/// `get` that drains its fresh values, kept apart from the user's names.
pub(super) fn draining_ident() -> syn::Ident {
    syn::Ident::new("__snapfit_draining", Span::mixed_site())
}

/// The reference to the `Draining` every build it drains reads.
pub(super) fn stop_ident() -> syn::Ident {
    syn::Ident::new("__snapfit_stop", Span::mixed_site())
}

/// Returns the build's `Stopped` when another build has failed, so that
/// no build starts after the first failure.
pub(super) fn stop_check() -> TokenStream {
    let stop = stop_ident();
    quote! {
        if let ::std::option::Option::Some(__snapfit_stopped) = #stop.stopped() {
            return ::std::result::Result::Err(__snapfit_stopped);
        }
    }
}
