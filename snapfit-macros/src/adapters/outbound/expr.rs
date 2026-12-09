//! Adapter: the expression that builds one dependency, from its step and its field's syntax.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use crate::adapters::syntax::{ContainerSyntax, FieldSyntax};
use crate::domain::{BuilderMethods, Call, Execution, Fallibility, Step, Wrapping};

mod argument;
mod cloned;
mod constructor;
mod factory;
mod fallible;
#[cfg(test)]
mod tests;

use argument::argument;
pub(super) use argument::place;
pub(super) use cloned::cloned;
use constructor::{constructor_call, function_ident};
use factory::factory_call;
pub(super) use fallible::variant_ident;

/// Where already-built singletons are read from while building a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ValueSource {
    /// Local `let` bindings inside `new()` / `try_new()`.
    Locals,
    /// The fields of the container inside a getter, or of a provider inside its `get`.
    SelfFields,
}

/// How the error of a fallible field leaves the function being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ErrorTarget<'a> {
    /// Wrapped into `snapfit::BuildError`.
    Boxed,
    /// Held as it is by the field's variant of this error enum.
    Typed(&'a syn::Ident),
}

/// Where a value is built: the container it belongs to, where its
/// prerequisites are read from, and where a failure goes.
#[derive(Debug, Clone, Copy)]
pub(super) struct Site<'a> {
    pub(super) container: &'a ContainerSyntax,
    pub(super) source: ValueSource,
    pub(super) errors: ErrorTarget<'a>,
}

pub(super) fn construct(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let args = step
        .prerequisites
        .iter()
        .map(|link| argument(link, step.syntax, site));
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
        (Execution::Async, Fallibility::Infallible) => awaited(call, field),
        (Execution::Async, Fallibility::Fallible) => {
            fallible::value(awaited(call, field), step, site)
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

/// `call.await`, with the `.await` at the field's `async` word, where rustc
/// reports a call that is no future.
fn awaited(call: TokenStream, field: &FieldSyntax) -> TokenStream {
    let span = field.asynchrony.as_ref().unwrap_or(&field.ident).span();
    let awaiting = quote_spanned!(span=> .await);
    quote!(#call #awaiting)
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
/// setter left out. The start's call is located at the start, so that
/// rustc reports a start that takes arguments there, and rustc 1.97
/// suggests no edit inside the attribute, though rustc 1.85 still may.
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
    let started = quote_spanned!(located_at(start.span())=> <#target>::#start());
    quote_spanned!(finish.span()=> (#started)#(.#setters(#args))*.#finish())
}

/// The private local a singleton is bound to inside `new()` / `try_new()`. A
/// prefix keeps it from clashing with anything the user has in scope, such as
/// a unit struct with the same name as a non-snake-case field.
pub(super) fn local_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("__snapfit_{}", field.unraw(), span = field.span())
}

/// The macro's own span, shown at `user`: rustc reports there, and still
/// takes the tokens for generated code, so that rustc 1.97 suggests no edit
/// inside the user's tokens and clippy lints none of them as the user's.
fn located_at(user: Span) -> Span {
    Span::call_site().located_at(user)
}
