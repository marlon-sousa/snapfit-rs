//! Adapter: a value whose async fresh values are joined under
//! `concurrent_build = true`, each built as a future of its own, and, in a
//! getter that drains, every value built only while no build has failed.
//! Plays the role of its parent.

use itertools::Itertools;
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};

use super::{Site, argument, cloned, construct};
use crate::adapters::outbound::draining::stop_check;
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{ContextPassing, Delivery, FreshValues, Gathering, Link, Step};

/// `{ let ... = ...; join!(...); value }`: what `step` receives, each bound
/// in the order `deps` lists it, the joined fresh values as futures, then
/// joined, so that `value`, written with `received`, builds from them,
/// once no build has failed when the getter drains.
pub(super) fn joining(
    step: &Step<&FieldSyntax>,
    site: Site<'_>,
    value: TokenStream,
) -> TokenStream {
    let runtime = &site.container.runtime;
    let bindings = step
        .prerequisites
        .iter()
        .enumerate()
        .map(|(position, link)| binding(position, link, step.syntax, site));
    let joined: Vec<_> = step
        .prerequisites
        .iter()
        .positions(is_joined)
        .map(received_ident)
        .collect();
    let join = (!joined.is_empty())
        .then(|| quote!(let (#(#joined,)*) = #runtime::__private::join!(#(#joined),*);));
    let check = site.fresh.is_drained().then(stop_check);
    quote!({
        #(#bindings)*
        #join
        #check
        #value
    })
}

/// What the call that builds the dependent is passed for `link`: the local
/// it is bound to, its failure passed on when the getter drains.
pub(super) fn received(position: usize, link: &Link<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let local = received_ident(position);
    match (link.gathering, site.fresh) {
        (Gathering::Joined, FreshValues::Drained) => quote!(#local?),
        _ => quote!(#local),
    }
}

/// `let __snapfit_received_<n> = ...;`, named by its place in `deps`: the
/// value, or, for a joined fresh value, the future that builds it, moving in
/// what it needs, with a clone of an owned context made before, while the
/// context is still there. The future's value is bound to its field's type,
/// so that a call that builds another type is reported at the field alone.
fn binding(
    position: usize,
    link: &Link<&FieldSyntax>,
    dependent: &FieldSyntax,
    site: Site<'_>,
) -> TokenStream {
    let local = received_ident(position);
    if !is_joined(link) {
        let value = argument(link, dependent, site);
        return quote!(let #local = #value;);
    }
    let ty = &link.step.syntax.ty;
    let value = construct(link.step.as_ref(), site);
    let built = quote!({
        let __snapfit_value: #ty = #value;
        __snapfit_value
    });
    let body = match site.fresh {
        FreshValues::Drained => quote!(::std::result::Result::Ok(#built)),
        FreshValues::Joined | FreshValues::OneAfterAnother => built,
    };
    let future = quote!(async move { #body });
    match (link.delivery, &dependent.context) {
        (Delivery::WithContext(ContextPassing::Cloned), Some(context)) => {
            let clone = cloned(context, quote!(context));
            quote!(let #local = {
                let context = #clone;
                #future
            };)
        }
        _ => quote!(let #local = #future;),
    }
}

/// Whether `link` is built as a future joined beside the others.
fn is_joined(link: &Link<&FieldSyntax>) -> bool {
    link.gathering.is_joined()
}

/// The local of the value at `position` among what a call receives, which
/// stays apart from the others when one field is passed to two setters.
fn received_ident(position: usize) -> syn::Ident {
    format_ident!("__snapfit_received_{position}", span = Span::mixed_site())
}
