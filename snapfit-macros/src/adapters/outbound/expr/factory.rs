//! Adapter: the call of a field's factory, with its inputs by name. Plays
//! the role of its parent.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::super::deprecation::container_name;
use super::super::factories::{inputs_ident, method_ident, trait_ident};
use super::{Argument, Site};
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Link, Step};

/// `<App as AppFactories>::build_auth(AppAuthInputs { config: ..., db: ... })`, at
/// the field, where a missing implementation of the trait is reported. The
/// container is named, at the field's span, since inside a provider's `get`
/// `Self` is the provider. The method has the field's span too, or
/// rustc reports the missing trait of an `async fn` twice.
pub(super) fn factory_call(
    step: &Step<&FieldSyntax>,
    site: Site<'_>,
    args: impl Iterator<Item = Argument>,
) -> TokenStream {
    let field = &step.syntax.ident;
    let mut container = container_name(site.container);
    container.set_span(field.span());
    let factories_trait = trait_ident(&site.container.ident);
    let mut method = method_ident(field);
    method.set_span(field.span());
    let inputs = inputs_ident(&site.container.ident, field);
    let fields = step
        .prerequisites
        .iter()
        .map(field_ident)
        .zip(args)
        .map(input)
        .chain(step.syntax.context.is_some().then(context_input));
    quote_spanned!(field.span()=> <#container as #factories_trait>::#method(#inputs { #(#fields),* }))
}

/// `#[allow(...)] config: <its value>`, a field of the inputs struct.
fn input((name, Argument { allows, value }): (&syn::Ident, Argument)) -> TokenStream {
    quote!(#allows #name: #value)
}

/// `context`, the field the getter's own context fills.
fn context_input() -> TokenStream {
    quote!(context)
}

fn field_ident<'a>(link: &'a Link<&'a FieldSyntax>) -> &'a syn::Ident {
    &link.step.syntax.ident
}
