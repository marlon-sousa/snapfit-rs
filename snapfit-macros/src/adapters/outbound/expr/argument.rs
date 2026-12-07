//! Adapter: what a step's call is passed for one prerequisite, as the
//! prerequisite's link delivers it.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use super::{Site, ValueSource, cloned, construct, local_ident};
use crate::adapters::outbound::providers::provider_value;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Delivery, Lifecycle, Link};

/// A singleton is cloned from where it already lives; a transient is built
/// fresh for every argument it is passed to, or passed as its provider.
pub(super) fn argument(link: &Link<FieldSyntax>, site: Site<'_>) -> TokenStream {
    let prerequisite = link.step.as_ref();
    match (link.delivery, prerequisite.lifecycle) {
        (Delivery::Provider, _) => provider_value(prerequisite, site),
        (Delivery::Value, Lifecycle::Transient) => construct(prerequisite, site),
        (Delivery::Value, Lifecycle::Singleton) => cloned(
            &prerequisite.syntax.ty,
            place(&prerequisite.syntax.ident, site.source),
        ),
    }
}

/// Where a built singleton is read from: its local in `new()` or `init()`,
/// or the field of the container or of a provider that holds it.
pub(in crate::adapters::outbound) fn place(field: &syn::Ident, source: ValueSource) -> TokenStream {
    match source {
        ValueSource::Locals => local_ident(field).into_token_stream(),
        ValueSource::SelfFields => quote!(self.#field),
    }
}
