//! Adapter: the factories trait and one inputs struct per factory, when any field has `build = factory`.

use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::ext::IdentExt;

use super::asyncness::asyncness;
use super::container_self::container_self;
use super::deprecation::container_name;
use super::getters::private_interfaces;
use super::providers::provider_ident;
use super::user_allows::user_allows;
use crate::adapters::syntax::located_at;
use crate::adapters::syntax::{FieldSyntax, Plan, pascal_case};
use crate::domain::{Delivery, Fallibility, Link, Step};

mod context;
#[cfg(test)]
mod tests;

use context::{ContextInput, context_input};

pub(super) fn emit_factories(plan: &Plan<'_>) -> TokenStream {
    let factories: Vec<_> = plan
        .declaration_order
        .iter()
        .filter(|step| step.call.is_factory())
        .collect();
    if factories.is_empty() {
        return TokenStream::new();
    }
    let container = &plan.syntax.ident;
    let vis = &plan.syntax.vis;
    let factories_trait = trait_ident(container);
    let shown = container.unraw();
    let trait_doc = format!(
        "The factories of `{shown}`, one for each field marked `build = factory`, which you implement on `{shown}`."
    );
    let methods = factories.iter().map(|step| method(container, step));
    let inputs = factories
        .iter()
        .map(|step| inputs_struct(container, vis, step));

    let factories_items = quote! {
        #[doc = #trait_doc]
        #vis trait #factories_trait {
            #(#methods)*
        }

        #(#inputs)*
    };
    container_self(factories_items, &container_name(plan.syntax))
}

/// `<Container>Factories`, shown at the container but with the macro's own
/// span, where rustc's naming lints do not look, as for each name below.
pub(super) fn trait_ident(container: &syn::Ident) -> syn::Ident {
    format_ident!(
        "{}Factories",
        container.unraw(),
        span = located_at(container.span())
    )
}

/// `build_<field>`, shown at the field but with the macro's own span, where
/// rustc's naming lints do not look, since `_bag` makes `build__bag`.
pub(super) fn method_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("build_{}", field.unraw(), span = located_at(field.span()))
}

/// `<Container><Field>Inputs`, the field's name in PascalCase.
pub(super) fn inputs_ident(container: &syn::Ident, field: &syn::Ident) -> syn::Ident {
    format_ident!(
        "{}{}Inputs",
        container.unraw(),
        pascal_case(field),
        span = located_at(container.span())
    )
}

/// `fn build_<field>(inputs: <Container><Field>Inputs) -> <field's type>;`,
/// or a `Result` of it, with the error type the field names or a boxed
/// error, for a fallible field; an `async fn` for an async field.
fn method(container: &syn::Ident, step: &Step<&FieldSyntax>) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &step.syntax;
    let method = method_ident(ident);
    let inputs = inputs_ident(container, ident);
    let elided = context_input(step).as_ref().and_then(ContextInput::elided);
    let doc = format!("Builds `{}` from its inputs.", ident.unraw());
    let allows = user_allows(step.syntax);
    let allow = private_interfaces(step);
    let asyncness = asyncness(step.execution);
    let output = match (step.fallibility, &step.syntax.error) {
        (Fallibility::Infallible, _) => quote!(#ty),
        (Fallibility::Fallible, Some(error)) => quote!(::std::result::Result<#ty, #error>),
        (Fallibility::Fallible, None) => quote! {
            ::std::result::Result<
                #ty,
                ::std::boxed::Box<dyn ::std::error::Error + ::std::marker::Send + ::std::marker::Sync>,
            >
        },
    };
    quote! {
        #[doc = #doc]
        #allows
        #allow
        #asyncness fn #method(inputs: #inputs #elided) -> #output;
    }
}

/// One `pub` field for each prerequisite, with its name and its field's type.
fn inputs_struct(
    container: &syn::Ident,
    vis: &syn::Visibility,
    step: &Step<&FieldSyntax>,
) -> TokenStream {
    let field = &step.syntax.ident;
    let inputs = inputs_ident(container, field);
    let doc = format!(
        "The dependencies `{}` is built from, by name, passed to `{}::{}`.",
        field.unraw(),
        trait_ident(container),
        method_ident(field)
    );
    let fields = step
        .prerequisites
        .iter()
        .map(|link| input_field(container, link));
    let (lifetime, context) = context_input(step).map_or((None, None), into_parts);
    quote! {
        #[doc = #doc]
        #vis struct #inputs #lifetime {
            #(#fields,)*
            #context
        }
    }
}

fn into_parts(input: ContextInput) -> (Option<TokenStream>, Option<TokenStream>) {
    (input.lifetime, Some(input.field))
}

/// An inputs struct's field: its type, its doc and the allows it keeps.
struct InputField {
    ty: TokenStream,
    doc: String,
    allows: TokenStream,
}

/// The prerequisite's own type, or its provider's when the link delivers one.
fn input_field(container: &syn::Ident, link: &Link<&FieldSyntax>) -> TokenStream {
    let prerequisite = link.step.as_ref();
    let FieldSyntax { ident, ty, .. } = &prerequisite.syntax;
    let InputField { ty, doc, allows } = match link.delivery {
        Delivery::Value | Delivery::WithContext(_) => InputField {
            ty: ty.to_token_stream(),
            doc: format!("The container's `{}`.", ident.unraw()),
            allows: input_allows(prerequisite),
        },
        Delivery::Provider => InputField {
            ty: provider_ident(container, ident).to_token_stream(),
            doc: format!("A provider of the container's `{}`.", ident.unraw()),
            allows: TokenStream::new(),
        },
    };
    quote! {
        #[doc = #doc]
        #allows
        pub #ident: #ty
    }
}

/// The field's own allows, then what a dispatched type's own allow quiets.
fn input_allows(prerequisite: &Step<&FieldSyntax>) -> TokenStream {
    let allows = user_allows(prerequisite.syntax);
    let allow = private_interfaces(prerequisite);
    quote!(#allows #allow)
}
