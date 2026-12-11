//! Adapter: the value each link passes to the call that builds its
//! dependent, as the link delivers it. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use super::{Site, ValueSource, cloned, construct, local_ident};
use crate::adapters::outbound::deprecation::container_field;
use crate::adapters::outbound::providers::provider_value;
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax};
use crate::domain::{ContextPassing, Delivery, Lifecycle, Link};

/// A singleton is cloned from where it already lives; a transient is passed
/// as its provider, or built fresh for every argument it is passed to, with
/// the dependent's own `context` when the link passes it on, the same
/// reference or the owned value itself, or, in a block of its own, a clone
/// of the owned value, spanned at the dependent's context type so that a
/// context that is not `Clone` is reported there.
pub(super) fn argument(
    link: &Link<&FieldSyntax>,
    dependent: &FieldSyntax,
    site: Site<'_>,
) -> TokenStream {
    let prerequisite = link.step.as_ref();
    match link.delivery {
        Delivery::Provider => provider_value(prerequisite, site),
        Delivery::WithContext(ContextPassing::Cloned) => match &dependent.context {
            Some(context) => {
                let clone = cloned(context, quote!(context));
                let built = construct(prerequisite, site);
                quote!({
                    let context = #clone;
                    #built
                })
            }
            // The resolver delivers a context only from a dependent that has
            // one, so a cloned context without one never reaches here.
            None => construct(prerequisite, site),
        },
        Delivery::WithContext(ContextPassing::Shared | ContextPassing::Moved) => {
            construct(prerequisite, site)
        }
        Delivery::Value => match prerequisite.lifecycle {
            Lifecycle::Transient => construct(prerequisite, site),
            Lifecycle::Singleton => cloned(
                &prerequisite.syntax.ty,
                place(site.container, prerequisite.syntax, site.source),
            ),
        },
    }
}

/// Where a built singleton is read from: its local in `new()` or `try_new()`,
/// or the field of the container or of a provider that holds it.
pub(in crate::adapters::outbound) fn place(
    container: &ContainerSyntax,
    field: &FieldSyntax,
    source: ValueSource,
) -> TokenStream {
    let ident = &field.ident;
    match source {
        ValueSource::Locals => local_ident(ident).into_token_stream(),
        ValueSource::ContainerFields => container_field(container, field),
        ValueSource::ProviderFields => quote!(self.#ident),
    }
}
