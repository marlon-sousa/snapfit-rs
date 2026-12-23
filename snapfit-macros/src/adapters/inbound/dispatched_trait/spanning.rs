//! Adapter: a dispatched trait's parameters, with their angle brackets shown
//! around the whole trait. Plays the role of its parent.

use syn::Token;

use crate::adapters::syntax::located_at;

/// The trait's generics, with `<` shown at its name and `>` at its closing
/// brace, both with the macro's own span. rustc suggests a type parameter
/// for a misspelt type inside another, such as the one in `Arc<Confg>`,
/// unless the type is written between those brackets, and with the
/// suggestion the error at the trait would differ from the one at each impl,
/// and so be reported twice. A trait with no parameters stays without
/// brackets.
pub(super) fn spanning_generics(item: &syn::ItemTrait) -> syn::Generics {
    let name = located_at(item.ident.span());
    let end = located_at(item.brace_token.span.close());
    let generics = item.generics.clone();
    syn::Generics {
        lt_token: generics.lt_token.map(|_| Token![<](name)),
        gt_token: generics.gt_token.map(|_| Token![>](end)),
        ..generics
    }
}
