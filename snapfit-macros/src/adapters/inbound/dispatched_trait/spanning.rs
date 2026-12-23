//! Adapter: a dispatched trait's parameters, with their angle brackets shown
//! around the whole trait. Plays the role of its parent.

use syn::Token;
use syn::spanned::Spanned;

/// The trait's generics, with `<` shown at its name and `>` at its closing
/// brace. rustc suggests a type parameter for a misspelt type inside
/// another, such as the one in `Arc<Confg>`, unless the type is written
/// between those brackets, and with the suggestion the error at the trait
/// would differ from the one at each impl, and so be reported twice. Each
/// bracket is only moved, and so stays the user's own, so that clippy lints
/// the parameters and rustc suggests a lifetime among them. A trait with no
/// parameters stays without brackets.
pub(super) fn spanning_generics(item: &syn::ItemTrait) -> syn::Generics {
    let name = item.ident.span();
    let end = item.brace_token.span.close();
    let generics = item.generics.clone();
    syn::Generics {
        lt_token: generics
            .lt_token
            .map(|lt| Token![<](lt.span().located_at(name))),
        gt_token: generics
            .gt_token
            .map(|gt| Token![>](gt.span().located_at(end))),
        ..generics
    }
}
