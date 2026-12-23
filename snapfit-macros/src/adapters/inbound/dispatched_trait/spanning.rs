//! Adapter: a dispatched trait as snapfit writes it back, with its angle
//! brackets shown around the whole trait. Plays the role of its parent.

use syn::Token;
use syn::spanned::Spanned;

/// The trait with `<` shown at its name and `>` at its closing brace. rustc
/// suggests a type parameter for a misspelt type inside another, such as the
/// one in `Arc<Confg>`, unless the type is written between those brackets,
/// and with the suggestion the error at the trait would differ from the one
/// at each impl, and so be reported twice. Each bracket is only moved, and so
/// stays the user's own, so that clippy lints the parameters and rustc
/// suggests a lifetime among them. A trait with no parameters stays without
/// brackets.
pub(super) fn spanning_trait(item: &syn::ItemTrait) -> syn::ItemTrait {
    let name = item.ident.span();
    let end = item.brace_token.span.close();
    let trait_ = item.clone();
    syn::ItemTrait {
        colon_token: Some(colon(item)),
        generics: syn::Generics {
            lt_token: trait_
                .generics
                .lt_token
                .map(|lt| Token![<](lt.span().located_at(name))),
            gt_token: trait_
                .generics
                .gt_token
                .map(|gt| Token![>](gt.span().located_at(end))),
            ..trait_.generics
        },
        ..trait_
    }
}

/// The colon before the supertraits, or, for a trait written without one, a
/// colon with nothing after it, shown where the trait's header ends. rustc
/// suggests a `where` clause after the last token of the header, which would
/// otherwise be the bracket shown at the closing brace.
fn colon(item: &syn::ItemTrait) -> Token![:] {
    let header_end = item
        .generics
        .gt_token
        .map_or_else(|| item.ident.span(), |gt| gt.span());
    item.colon_token.unwrap_or_else(|| Token![:](header_end))
}
