//! Adapter: the value each link passes to the call that builds its
//! dependent, as the link delivers it. Plays the role of its parent.

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::spanned::Spanned;

use super::{Site, ValueSource, cloned, construct, local_ident};
use crate::adapters::outbound::deprecation::container_field;
use crate::adapters::outbound::providers::provider_value;
use crate::adapters::outbound::user_allows::user_allows;
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax, located_at, unwrapped};
use crate::domain::{ContextPassing, Delivery, Lifecycle, Link, Step};

/// A value a call receives, and the allows of the field it is of, which its
/// dependent's code keeps around that value alone.
pub(super) struct Argument {
    pub(super) allows: TokenStream,
    pub(super) value: TokenStream,
}

impl Argument {
    /// `#[allow(...)] value`, as a call takes it: a block of its own would
    /// lose rustc's label at the dependent that does not take the value.
    pub(super) fn in_call(self) -> TokenStream {
        let Self { allows, value } = self;
        quote!(#allows #value)
    }
}

/// The value of a link, with the allows of the field it is of. A singleton
/// is cloned from where it already lives; a transient is passed
/// as its provider, or built fresh for every argument it is passed to, with
/// the dependent's own `context` when the link passes it on, the same
/// reference or the owned value itself, or, in a block of its own, a clone
/// of the owned value, spanned at the dependent's context type so that a
/// context that is not `Clone` is reported there.
pub(super) fn argument(
    link: &Link<&FieldSyntax>,
    dependent: &FieldSyntax,
    site: Site<'_>,
) -> Argument {
    Argument {
        allows: argument_allows(link),
        value: argument_value(link, dependent, site),
    }
}

/// The allows of the field a link is of; a provider's fields carry their own.
pub(super) fn argument_allows(link: &Link<&FieldSyntax>) -> TokenStream {
    match link.delivery {
        Delivery::Provider => TokenStream::new(),
        Delivery::Value | Delivery::WithContext(_) => user_allows(link.step.syntax),
    }
}

fn argument_value(
    link: &Link<&FieldSyntax>,
    dependent: &FieldSyntax,
    site: Site<'_>,
) -> TokenStream {
    let prerequisite = link.step.as_ref();
    match link.delivery {
        Delivery::Provider => located_provider(prerequisite, site),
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

/// The provider passed to a dependent, its path and braces located at the
/// transient's type, so that a dependent whose function or setter takes
/// another type, such as the transient's own, is reported there, as a
/// dependency of another type is, and not at `#[container]`. The fields keep
/// their own spans, and the literal stays the call's argument, so rustc 1.97
/// still labels the dependent and reports each dependent apart.
fn located_provider(transient: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let at = located_at(unwrapped(&transient.syntax.ty).span());
    provider_value(transient, site)
        .into_iter()
        .map(|token| token_at(token, at))
        .collect()
}

/// `token` at `span`; a group keeps the spans of what it holds.
fn token_at(mut token: TokenTree, span: Span) -> TokenTree {
    token.set_span(span);
    token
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
