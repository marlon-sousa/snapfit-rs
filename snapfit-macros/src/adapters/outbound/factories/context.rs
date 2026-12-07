//! Adapter: the `context` field of a factory transient's inputs struct, and
//! the lifetime the struct declares for a borrowed one. Plays the role of
//! its parent.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;

use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Borrowing, Step};

/// The inputs struct's `context` field, and the struct's lifetime
/// parameter when the context is borrowed for a lifetime the struct declares.
pub(super) struct ContextInput {
    pub(super) lifetime: Option<TokenStream>,
    pub(super) field: TokenStream,
}

impl ContextInput {
    /// `<'_>`, for the factory method's inputs, when the struct declares a lifetime.
    pub(super) fn elided(&self) -> Option<TokenStream> {
        self.lifetime.is_some().then(elided_lifetime)
    }
}

/// The context input of a step whose field takes a context, or none.
pub(super) fn context_input(step: &Step<FieldSyntax>) -> Option<ContextInput> {
    let written = step.syntax.context.as_ref()?;
    let doc = format!(
        "The context the caller passed to build `{}` with.",
        step.syntax.ident.unraw()
    );
    let (lifetime, ty) = match step.context {
        Some(Borrowing::Shared) => {
            let lifetime = syn::Lifetime::new("'a", Span::call_site());
            (Some(quote!(<#lifetime>)), with_lifetime(written, lifetime))
        }
        _ => (None, written.clone()),
    };
    Some(ContextInput {
        lifetime,
        field: quote! {
            #[doc = #doc]
            pub context: #ty,
        },
    })
}

/// The context's type with its outer reference borrowed for `lifetime`,
/// through the groups and parentheses written around it.
fn with_lifetime(ty: &syn::Type, lifetime: syn::Lifetime) -> syn::Type {
    match ty {
        syn::Type::Group(group) => syn::Type::Group(syn::TypeGroup {
            elem: Box::new(with_lifetime(&group.elem, lifetime)),
            ..group.clone()
        }),
        syn::Type::Paren(paren) => syn::Type::Paren(syn::TypeParen {
            elem: Box::new(with_lifetime(&paren.elem, lifetime)),
            ..paren.clone()
        }),
        syn::Type::Reference(reference) => syn::Type::Reference(syn::TypeReference {
            lifetime: Some(lifetime),
            ..reference.clone()
        }),
        other => other.clone(),
    }
}

fn elided_lifetime() -> TokenStream {
    quote!(<'_>)
}
