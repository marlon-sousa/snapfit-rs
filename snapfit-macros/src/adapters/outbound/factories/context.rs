//! Adapter: the `context` field of a factory transient's inputs struct, and
//! the lifetime the struct declares for a borrowed one. Plays the role of
//! its parent.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::visit::Visit;

use super::user_allows;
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
pub(super) fn context_input(step: &Step<&FieldSyntax>) -> Option<ContextInput> {
    let written = step.syntax.context.as_ref()?;
    let doc = format!(
        "The context the caller passed to build `{}` with.",
        step.syntax.ident.unraw()
    );
    let allows = user_allows(step.syntax);
    let (lifetime, ty) = match step.context {
        Some(Borrowing::Shared) => {
            let lifetime = free_lifetime(written);
            (Some(quote!(<#lifetime>)), with_lifetime(written, lifetime))
        }
        _ => (None, written.clone()),
    };
    Some(ContextInput {
        lifetime,
        field: quote! {
            #[doc = #doc]
            #allows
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

/// `'a`, or the first of `'b` to `'z` the context does not write, as in
/// `&dyn for<'a> Fn(&'a str)`, so that the struct's lifetime never shadows
/// one of the context's.
fn free_lifetime(context: &syn::Type) -> syn::Lifetime {
    let mut written = WrittenLifetimes::default();
    written.visit_type(context);
    let name = ('a'..='z')
        .map(lifetime_named)
        .find(|name| written.lacks(name))
        .unwrap_or_else(|| written.longer_than_any());
    syn::Lifetime::new(&name, Span::call_site())
}

fn lifetime_named(letter: char) -> String {
    format!("'{letter}")
}

/// Every lifetime written in a type, by name.
#[derive(Default)]
struct WrittenLifetimes(HashSet<String>);

impl WrittenLifetimes {
    fn lacks(&self, name: &String) -> bool {
        !self.0.contains(name)
    }

    /// A name longer than every one written, for a context that writes all
    /// of `'a` to `'z`.
    fn longer_than_any(&self) -> String {
        let longest = self.0.iter().map(String::len).max().unwrap_or_default();
        format!("'{}", "z".repeat(longest))
    }
}

impl<'ast> Visit<'ast> for WrittenLifetimes {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        self.0.insert(format!("'{}", lifetime.ident.unraw()));
    }
}

fn elided_lifetime() -> TokenStream {
    quote!(<'_>)
}
