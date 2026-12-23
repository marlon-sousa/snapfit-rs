//! Adapter: the user's dispatched trait written back.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use super::empty_generics::empty_generics;
use crate::adapters::syntax::TraitSyntax;

#[cfg(test)]
mod tests;

/// The trait `syntax` holds, with empty generics when it has no parameters.
/// syn would write everything else back, but leaves those out, and a colon
/// with no supertrait after it.
pub(crate) fn emit_trait_definition(syntax: &TraitSyntax) -> TokenStream {
    let syn::ItemTrait {
        attrs,
        vis,
        unsafety,
        auto_token,
        trait_token,
        ident,
        generics,
        colon_token,
        supertraits,
        brace_token,
        items,
        ..
    } = &syntax.item;
    let (outer, inner): (Vec<_>, Vec<_>) = attrs.iter().partition(is_outer);
    let parameters = if generics.params.is_empty() {
        empty_generics(ident)
    } else {
        quote!(#generics)
    };
    let where_clause = &generics.where_clause;
    let mut definition = quote! {
        #(#outer)*
        #vis #unsafety #auto_token #trait_token #ident #parameters #colon_token #supertraits #where_clause
    };
    brace_token.surround(&mut definition, |body| {
        quote!(#(#inner)* #(#items)*).to_tokens(body);
    });
    definition
}

fn is_outer(attr: &&syn::Attribute) -> bool {
    matches!(attr.style, syn::AttrStyle::Outer)
}
