//! Adapter: the value each link passes to the call that builds its
//! dependent. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use super::{Site, ValueSource, cloned, construct, local_ident};
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{ContextPassing, Delivery, Link};

/// A singleton is cloned from where it already lives; a transient is built
/// fresh for every argument it is passed to, with the dependent's own
/// `context` when the link passes it on, the same reference or the owned
/// value itself, or, in a block of its own, a clone of the owned value,
/// spanned at the dependent's context type so that a context that is not
/// `Clone` is reported there.
pub(super) fn argument(
    link: &Link<FieldSyntax>,
    dependent: &FieldSyntax,
    site: Site<'_>,
) -> TokenStream {
    let prerequisite = &link.step;
    match (link.delivery, &dependent.context) {
        (Delivery::WithContext(ContextPassing::Cloned), Some(context)) => {
            let clone = cloned(context, quote!(context));
            let built = construct(prerequisite, site);
            quote!({
                let context = #clone;
                #built
            })
        }
        _ if prerequisite.lifecycle.is_transient() => construct(prerequisite, site),
        _ => {
            let ident = &prerequisite.syntax.ident;
            let place = match site.source {
                ValueSource::Locals => local_ident(ident).into_token_stream(),
                ValueSource::SelfFields => quote!(self.#ident),
            };
            cloned(&prerequisite.syntax.ty, place)
        }
    }
}
