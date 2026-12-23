//! Adapter: reads an `extend_static_dispatch(<Name>, [...])`. Plays the role
//! of its parent.

use proc_macro2::TokenStream;

use super::super::type_inspector::compact_type_tokens;
use super::site::Site;
use super::{Extension, type_name_of};
use crate::adapters::syntax::NamedType;
use crate::domain::{DomainErrors, TypeName, Unreadability, Variant};

/// `<Name>, [...]`.
pub(super) fn extension(
    site: Site,
    first: TokenStream,
    rest: &[TokenStream],
) -> Result<Extension, DomainErrors> {
    let name = syn::parse2::<syn::Path>(first)
        .map_err(|error| site.syn_error(&error))
        .and_then(|path| site.single_name(&path));
    let type_name = name.and_then(|ident| type_name_of(&ident));
    let list =
        match rest {
            [] => Ok(None),
            [list] => site.type_list(list.clone()).map(Some),
            [_, second, ..] => Err(site.unreadable(Unreadability::SecondList(
                compact_type_tokens(second.clone()),
            ))),
        };
    DomainErrors::join(type_name, list, |type_name, list| {
        listed(site, type_name, list)
    })?
}

/// The extension, which must list the types it adds.
fn listed(
    site: Site,
    type_name: TypeName,
    list: Option<Vec<Variant<NamedType>>>,
) -> Result<Extension, DomainErrors> {
    let variants = list.ok_or_else(|| site.without_list(&type_name))?;
    Ok(Extension::new(type_name, site.position, variants))
}
