//! Adapter: what a transient's call receives, each bound to a local of its
//! own before the call, its async fresh values joined under
//! `concurrent_build = true`, each built as a future of its own, and, in a
//! getter that drains, every value built only while no build has failed.
//! Plays the role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::spanned::Spanned;

use super::{Argument, Site, argument, argument::argument_allows, cloned, construct};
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
        .enumerate()
        .filter(|(_, link)| site.fresh.joins(link.gathering))
        .map(|(position, link)| received_ident(position, link))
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
pub(super) fn received(position: usize, link: &Link<&FieldSyntax>, site: Site<'_>) -> Argument {
    let local = received_ident(position, link);
    let value = match (link.gathering, site.fresh) {
        (Gathering::Joined, FreshValues::Drained) => quote!(#local?),
        _ => quote!(#local),
    };
    Argument {
        allows: TokenStream::new(),
        value,
    }
}

/// `let __snapfit_received_<n> = ...;`, named by its place in `deps`: the
/// value, or, for a joined fresh value, the future that builds it, moving in
/// what it needs, with a clone of an owned context made before, while the
/// context is still there. The future's value is bound to its field's type
/// by `construct`, as every transient's is.
fn binding(
    position: usize,
    link: &Link<&FieldSyntax>,
    dependent: &FieldSyntax,
    site: Site<'_>,
) -> TokenStream {
    let local = received_ident(position, link);
    if !site.fresh.joins(link.gathering) {
        let Argument { allows, value } = argument(link, dependent, site);
        return quote!(#allows let #local = #value;);
    }
    let built = construct(link.step.as_ref(), site);
    let body = match site.fresh {
        FreshValues::Drained => quote!(::std::result::Result::Ok(#built)),
        FreshValues::Joined | FreshValues::OneAfterAnother => built,
    };
    let future = quote!(async move { #body });
    let allows = argument_allows(link);
    match (link.delivery, &dependent.context) {
        (Delivery::WithContext(ContextPassing::Cloned), Some(context)) => {
            let clone = cloned(context, quote!(context));
            quote!(#allows let #local = {
                let context = #clone;
                #future
            };)
        }
        _ => quote!(#allows let #local = #future;),
    }
}

/// The local of the value at `position` among what a call receives, which
/// stays apart from the others when one field is passed to two setters,
/// shown at the type of the field it holds, where rustc reports a call that
/// does not take it.
fn received_ident(position: usize, link: &Link<&FieldSyntax>) -> syn::Ident {
    format_ident!(
        "__snapfit_received_{position}",
        span = Span::mixed_site().located_at(link.step.syntax.ty.span())
    )
}
