//! Adapter: the expression that builds one dependency, from its step and its field's syntax.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use crate::adapters::syntax::{ContainerSyntax, FieldSyntax, located_at};
use crate::domain::{Binding, Execution, Fallibility, FreshValues, Step};

mod argument;
mod builder;
mod called;
mod checked;
mod cloned;
mod constructor;
mod factory;
mod fallible;
mod fresh;
#[cfg(test)]
mod tests;
mod wrapping;

pub(super) use argument::place;
use argument::{Argument, argument};
pub(super) use called::built_type;
use called::{Called, called};
use checked::checked;
pub(super) use cloned::cloned;
pub(super) use fallible::variant_ident;
use wrapping::wrapped;

/// Where already-built singletons are read from while building a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ValueSource {
    /// Local `let` bindings inside `new()` / `try_new()`.
    Locals,
    /// The fields of the container, inside a getter.
    ContainerFields,
    /// The fields of a provider, inside its `get` or its `clone`.
    ProviderFields,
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
/// prerequisites are read from, where a failure goes, and whether the code
/// around it is async.
#[derive(Debug, Clone, Copy)]
pub(super) struct Site<'a> {
    pub(super) container: &'a ContainerSyntax,
    pub(super) source: ValueSource,
    pub(super) errors: ErrorTarget<'a>,
    /// How the fresh values of a transient's chain are built.
    pub(super) fresh: FreshValues,
    /// Whether the code the value is built in is async, an `async fn` or block.
    pub(super) body: Execution,
}

/// The value of `step`, bound to `__snapfit_transient`, typed with the
/// field's own type tokens, when its step binds everything, so that every
/// place that builds it writes the same diagnostic for a mistake in what
/// builds it (SPEC.md, §4.A).
pub(super) fn construct(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let value = untyped_value(step, site);
    match step.binding {
        Binding::Everything => {
            let ty = &step.syntax.ty;
            let local = quote_spanned!(located_at(step.syntax.ident.span())=> __snapfit_transient);
            quote!({
                let #local: #ty = #value;
                #local
            })
        }
        Binding::Nothing | Binding::Received | Binding::ReceivedAndAwaited => value,
    }
}

/// The value of `step`, bound to no type, with what it receives bound
/// before its call when its step says so: a typed block passed straight to
/// the call would lose rustc's label at the call and its note naming the
/// function, when the call does not take it.
fn untyped_value(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    if step.binds_received(site.fresh) {
        let received = step
            .prerequisites
            .iter()
            .enumerate()
            .map(|(position, link)| fresh::received(position, link, site));
        fresh::joining(step, site, built(step, site, received))
    } else {
        let args = step
            .prerequisites
            .iter()
            .map(|link| argument(link, step.syntax, site));
        built(step, site, args)
    }
}

/// The value of `step`, built from `args`.
fn built(
    step: &Step<&FieldSyntax>,
    site: Site<'_>,
    args: impl Iterator<Item = Argument>,
) -> TokenStream {
    let field = &step.syntax;
    let Called {
        call,
        wrapping,
        built_type,
    } = called(step, site, args);
    // The call's first token, which a stable compiler gives as the call's
    // span, where rustc reports a value of another type.
    let at = call.span();
    let returned = match step.execution {
        Execution::Async => awaited(call, step),
        Execution::Sync => call,
    };
    let unwrapped = match step.fallibility {
        Fallibility::Fallible => fallible::value(returned, step, site),
        Fallibility::Infallible => returned,
    };
    wrapped(
        checked(unwrapped, built_type, step, at, site),
        field,
        wrapping,
    )
}

/// `call` awaited through `IntoFuture::into_future` on a binding, spanned at
/// the field's `async` word, or its name, so that a call that is no future
/// is one error there however many places await it, with the call in a
/// `match` scrutinee, whose temporaries live across the `.await`; bound to
/// `__snapfit_awaited`, shown at the field's type, first when its step says
/// so, since a value of another type reported at the `.await` would be
/// reported at every place.
fn awaited(call: TokenStream, step: &Step<&FieldSyntax>) -> TokenStream {
    let field = &step.syntax;
    let span = field.asynchrony.as_ref().unwrap_or(&field.ident).span();
    let called = quote_spanned!(span=> __snapfit_called);
    let awaiting = quote_spanned!(span=> match #call {
        #called => ::std::future::IntoFuture::into_future(#called).await,
    });
    if !step.binding.binds_awaited() {
        return awaiting;
    }
    let local = quote_spanned!(located_at(field.ty.span())=> __snapfit_awaited);
    quote!({
        let #local = #awaiting;
        #local
    })
}

/// The private local a singleton is bound to inside `new()` / `try_new()`. A
/// prefix keeps it from clashing with anything the user has in scope, such as
/// a unit struct with the same name as a non-snake-case field. It is shown at
/// the field but has the macro's own span, where rustc's naming lints do not
/// look, since `_config` makes `__snapfit__config`.
pub(super) fn local_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!(
        "__snapfit_{}",
        field.unraw(),
        span = located_at(field.span())
    )
}
