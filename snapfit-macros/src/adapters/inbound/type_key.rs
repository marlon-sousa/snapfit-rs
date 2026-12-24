//! Adapter: the key a policy compares a type by, spelt as rustc reads it.

use proc_macro2::{Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::ext::IdentExt;
use syn::visit_mut::{self, VisitMut};

use super::type_inspector::compact_type_tokens;
use crate::adapters::syntax::unwrapped;
use crate::domain::TypeKey;

/// The key of `ty`: compacted as its name is, which reads a group a
/// `macro_rules!` puts around what it passes as what it holds, with every
/// type or bound in parentheses read as what is inside them and every raw
/// identifier written plain.
pub(super) fn type_key(ty: &syn::Type) -> TypeKey {
    let mut ty = ty.clone();
    WithoutParentheses.visit_type_mut(&mut ty);
    TypeKey::new(compact_type_tokens(plain_tokens(ty.to_token_stream())))
}

/// Takes the parentheses off every type and every bound, except that a trait
/// object with several bounds always has them: `Fn() -> &'static (dyn Reader)
/// + Send` and `Fn() -> &'static (dyn Reader + Send)` are different types.
struct WithoutParentheses;

impl VisitMut for WithoutParentheses {
    fn visit_type_mut(&mut self, ty: &mut syn::Type) {
        visit_mut::visit_type_mut(self, ty);
        let inner = unwrapped(ty).clone();
        *ty = if has_several_bounds(&inner) {
            syn::Type::Paren(syn::TypeParen {
                paren_token: syn::token::Paren::default(),
                elem: Box::new(inner),
            })
        } else {
            inner
        };
    }

    fn visit_trait_bound_mut(&mut self, bound: &mut syn::TraitBound) {
        visit_mut::visit_trait_bound_mut(self, bound);
        bound.paren_token = None;
    }
}

fn has_several_bounds(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::TraitObject(object) if object.bounds.len() > 1)
}

/// The tokens with every raw identifier written plain.
fn plain_tokens(tokens: TokenStream) -> TokenStream {
    tokens.into_iter().map(plain_tree).collect()
}

fn plain_tree(tree: TokenTree) -> TokenTree {
    match tree {
        TokenTree::Ident(ident) => TokenTree::Ident(ident.unraw()),
        TokenTree::Group(group) => {
            let mut inner = Group::new(group.delimiter(), plain_tokens(group.stream()));
            inner.set_span(group.span());
            TokenTree::Group(inner)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests;
