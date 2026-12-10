//! Test support: the container read as the macro reports it, with every
//! setting it refuses as an error.

use proc_macro2::TokenStream;

use super::parse_attribute;
use crate::adapters::syntax::Declaration;
use crate::domain::{Accepted, DomainErrors};

/// The container read from `args` and `item`, or every problem found,
/// the settings it refuses included.
pub(crate) fn parsed_attribute(
    args: TokenStream,
    item: &syn::ItemStruct,
) -> Result<Declaration, DomainErrors> {
    parse_attribute(args, item).and_then(Accepted::finish)
}
