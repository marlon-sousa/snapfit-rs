//! Adapter: the `context` field of a factory transient's inputs struct, and
//! the lifetime the struct declares for a borrowed one. Plays the role of
//! its parent.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::visit::Visit;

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
            let lifetime = free_lifetime(written);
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

/// `'a`, or the first of `'b` to `'z` the context does not write, as in
/// `&dyn for<'a> Fn(&'a str)`, so that the struct's lifetime never shadows
/// one of the context's; a name no one writes when a type macro in the
/// context hides what it writes.
fn free_lifetime(context: &syn::Type) -> syn::Lifetime {
    let mut written = WrittenLifetimes::default();
    written.visit_type(context);
    let free = ('a'..='z')
        .map(lifetime_named)
        .find(|name| written.lacks(name));
    let name = match (written.hidden, free) {
        (false, Some(name)) => name,
        _ => HIDDEN_FROM_USERS.to_string(),
    };
    syn::Lifetime::new(&name, Span::call_site())
}

/// The lifetime of the inputs struct when no letter is surely free.
const HIDDEN_FROM_USERS: &str = "'__snapfit_context";

fn lifetime_named(letter: char) -> String {
    format!("'{letter}")
}

/// Every lifetime written in a type, by name, and whether a type macro in
/// it may write more.
#[derive(Default)]
struct WrittenLifetimes {
    names: HashSet<String>,
    hidden: bool,
}

impl WrittenLifetimes {
    fn lacks(&self, name: &String) -> bool {
        !self.names.contains(name)
    }
}

impl<'ast> Visit<'ast> for WrittenLifetimes {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        self.names.insert(lifetime.to_string());
    }

    fn visit_macro(&mut self, _: &'ast syn::Macro) {
        self.hidden = true;
    }
}

fn elided_lifetime() -> TokenStream {
    quote!(<'_>)
}
