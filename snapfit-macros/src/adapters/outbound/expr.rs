//! Adapter: the expression that builds one dependency, from its step and its field's syntax.

use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use super::factories::{inputs_ident, method_ident, trait_ident};
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax};
use crate::domain::{
    BuilderMethods, Call, Constructor, Execution, Fallibility, FunctionName, Link, Step, Wrapping,
};

mod cloned;
mod fallible;
#[cfg(test)]
mod tests;

pub(super) use cloned::cloned;

/// Where already-built singletons are read from while building a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ValueSource {
    /// Local `let` bindings inside `new()` / `init()`.
    Locals,
    /// The container's own fields inside a getter.
    SelfFields,
}

/// Where a value is built: the container it belongs to, and where its
/// prerequisites are read from.
#[derive(Debug, Clone, Copy)]
pub(super) struct Site<'a> {
    pub(super) container: &'a ContainerSyntax,
    pub(super) source: ValueSource,
}

pub(super) fn construct(step: &Step<FieldSyntax>, site: Site<'_>) -> TokenStream {
    let args = step
        .prerequisites
        .iter()
        .map(|link| argument(&link.step, site));
    let field = &step.syntax;
    let (call, wrapping) = match &step.call {
        Call::Constructor {
            constructor,
            wrapping,
        } => (
            constructor_call(target(field, *wrapping), constructor, field, site, args),
            *wrapping,
        ),
        Call::Builder { methods, wrapping } => (
            builder_call(target(field, *wrapping), methods, field, args),
            *wrapping,
        ),
        Call::Factory => (factory_call(step, site, args), Wrapping::None),
    };
    let value = match (step.execution, step.fallibility) {
        (Execution::Async, Fallibility::Infallible) => quote!(#call.await?),
        (Execution::Async, Fallibility::Fallible) => {
            fallible::value(quote!(#call.await), step, site)
        }
        (Execution::Sync, Fallibility::Fallible) => fallible::value(call, step, site),
        (Execution::Sync, Fallibility::Infallible) => call,
    };
    match (wrapping, &field.implementation) {
        // Only the coerced local carries the type's span, where an
        // implementation of another trait is reported; `Arc::new` keeps the
        // macro's span, so clippy does not lint it as the user's code.
        (Wrapping::Arc, Some(implementation)) => {
            let coerced = quote_spanned!(implementation.span()=> __snapfit_implementation);
            quote!({
                let #coerced = ::std::sync::Arc::new(#value);
                #coerced
            })
        }
        (Wrapping::Arc, None) => quote!(::std::sync::Arc::new(#value)),
        (Wrapping::ArcOfVariant, implementation) => {
            let variant = variant(&field.arc_inner, implementation.as_ref(), value);
            quote!(::std::sync::Arc::new(#variant))
        }
        (Wrapping::Variant, implementation) => variant(&field.ty, implementation.as_ref(), value),
        (Wrapping::None, _) => value,
    }
}

/// `<Name>::of(value)`, spanned at the field's `implementation`, so that a
/// type the list holds under two spellings, which `of` cannot choose
/// between, is reported at the field rather than at the container.
fn variant(
    dispatched: &syn::Type,
    implementation: Option<&syn::Type>,
    value: TokenStream,
) -> TokenStream {
    let span = implementation.map_or_else(Span::call_site, Spanned::span);
    quote_spanned!(span=> <#dispatched>::of(#value))
}

/// A singleton is cloned from where it already lives; a transient is built
/// fresh for every argument it is passed to.
fn argument(prerequisite: &Step<FieldSyntax>, site: Site<'_>) -> TokenStream {
    if prerequisite.lifecycle.is_transient() {
        return construct(prerequisite, site);
    }
    let ident = &prerequisite.syntax.ident;
    let place = match site.source {
        ValueSource::Locals => local_ident(ident).into_token_stream(),
        ValueSource::SelfFields => quote!(self.#ident),
    };
    cloned(&prerequisite.syntax.ty, place)
}

/// `<Self as AppFactories>::build_auth(AppAuthInputs { config: ..., db: ... })`, at
/// the field, where a missing implementation of the trait is reported.
fn factory_call(
    step: &Step<FieldSyntax>,
    site: Site<'_>,
    args: impl Iterator<Item = TokenStream>,
) -> TokenStream {
    let field = &step.syntax.ident;
    let factories_trait = trait_ident(&site.container.ident);
    let method = method_ident(field);
    let inputs = inputs_ident(&site.container.ident, field);
    let names = step.prerequisites.iter().map(field_ident);
    quote_spanned!(field.span()=> <Self as #factories_trait>::#method(#inputs { #(#names: #args),* }))
}

/// The type whose function builds the value: the type `implementation`
/// names, or `T` when the field holds `Arc<T>`. A variant is built only
/// from the implementation a field names.
fn target(field: &FieldSyntax, wrapping: Wrapping) -> &syn::Type {
    match (&field.implementation, wrapping) {
        (Some(implementation), _) => implementation,
        (None, Wrapping::Arc | Wrapping::ArcOfVariant) => &field.arc_inner,
        (None, Wrapping::None | Wrapping::Variant) => &field.ty,
    }
}

/// `<T>::builder().disk(...).memory(...).build()`, each name with the user's
/// own token: the setter's label or `deps` entry, and the start and finish of
/// `builder(...)`, or the `builder` word for the ones left out. The chain
/// itself is spanned at the finish, where a typestate builder reports a
/// setter left out.
fn builder_call(
    target: &syn::Type,
    methods: &BuilderMethods,
    field: &FieldSyntax,
    args: impl Iterator<Item = TokenStream>,
) -> TokenStream {
    let (start, finish) = match &field.builder {
        Some(builder) => (builder.start.clone(), builder.finish.clone()),
        None => (
            function_ident(&methods.start),
            function_ident(&methods.finish),
        ),
    };
    let setters = &field.setters;
    quote_spanned!(finish.span()=> <#target>::#start()#(.#setters(#args))*.#finish())
}

/// `<T>::new(...)`, `<T as Default>::default()`, or `<T>::connect(...)` with
/// the user's own `connect`, from the field's `build` or the container's
/// `leaf_build`.
fn constructor_call(
    target: &syn::Type,
    constructor: &Constructor,
    field: &FieldSyntax,
    site: Site<'_>,
    args: impl Iterator<Item = TokenStream>,
) -> TokenStream {
    match constructor {
        Constructor::New => quote!(<#target>::new(#(#args),*)),
        Constructor::Default => quote!(<#target as ::std::default::Default>::default()),
        Constructor::Named(function) => {
            let function = field
                .constructor
                .as_ref()
                .or(site.container.leaf_constructor.as_ref())
                .cloned()
                .unwrap_or_else(|| function_ident(function));
            quote!(<#target>::#function(#(#args),*))
        }
    }
}

fn field_ident(link: &Link<FieldSyntax>) -> &syn::Ident {
    &link.step.syntax.ident
}

fn function_ident(function: &FunctionName) -> syn::Ident {
    format_ident!("{}", function.as_str())
}

/// The private local a singleton is bound to inside `new()` / `init()`. A
/// prefix keeps it from clashing with anything the user has in scope, such as
/// a unit struct with the same name as a non-snake-case field.
pub(super) fn local_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("__snapfit_{}", field.unraw(), span = field.span())
}
