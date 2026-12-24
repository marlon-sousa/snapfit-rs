//! Adapter: the empty generics of an item snapfit writes under a name of the
//! user's, so that rustc suggests no type parameter for it.

use proc_macro2::TokenStream;
use quote::quote_spanned;

use crate::adapters::syntax::located_at;

/// `<>`, after `name`, shown at it with the macro's own span, without which
/// rustc suggests a type parameter of this item for a misspelt type such as
/// the one in `Arc<Confg>`, and so reports the mistake twice.
pub(super) fn empty_generics(name: &syn::Ident) -> TokenStream {
    quote_spanned!(located_at(name.span())=> <>)
}
