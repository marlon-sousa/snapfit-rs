//! Adapter: items written outside the container's `impl`, such as a
//! provider, the factories trait and its inputs structs, or a dispatched
//! type's alias and checks, with every `Self` the user wrote naming the
//! container, as it does in the container's own getters.

use proc_macro2::{Group, Ident, TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit_mut::{self, VisitMut};

#[cfg(test)]
mod tests;

/// `items`, each `Self` in them replaced by `container`, shown where the
/// `Self` was, except within an item nested in them, such as an `impl`
/// written in a const block of a type, where `Self` names that item.
/// Tokens that are not items are returned as they are.
pub(super) fn container_self(items: TokenStream, container: &Ident) -> TokenStream {
    let Ok(mut file) = syn::parse2::<syn::File>(items.clone()) else {
        return items;
    };
    ContainerSelf(container).visit_file_mut(&mut file);
    file.into_token_stream()
}

/// `path`, each `Self` in it replaced by `container`, for a path written
/// into items of snapfit's own, such as a trait with its arguments in a
/// bound, where `Self` would not name the container.
pub(super) fn path_naming_container(path: &syn::Path, container: &Ident) -> syn::Path {
    let mut path = path.clone();
    ContainerSelf(container).visit_path_mut(&mut path);
    path
}

/// `ty`, each `Self` in it replaced by `container`, for a type written into
/// an item that `container_self` does not read.
pub(super) fn type_naming_container(ty: &syn::Type, container: &Ident) -> syn::Type {
    let mut ty = ty.clone();
    ContainerSelf(container).visit_type_mut(&mut ty);
    ty
}

/// Renames `Self` in the items it is given, but not in the items nested in
/// them; within a macro's tokens, whose syntax it cannot know, it renames
/// every `Self`.
struct ContainerSelf<'a>(&'a Ident);

impl VisitMut for ContainerSelf<'_> {
    fn visit_file_mut(&mut self, file: &mut syn::File) {
        file.items
            .iter_mut()
            .for_each(|item| visit_mut::visit_item_mut(self, item));
    }

    /// Only an item nested in those given comes here.
    fn visit_item_mut(&mut self, _nested: &mut syn::Item) {}

    /// A receiver is snapfit's own `&self`, whose type syn spells `&Self`.
    fn visit_receiver_mut(&mut self, _receiver: &mut syn::Receiver) {}

    fn visit_ident_mut(&mut self, ident: &mut Ident) {
        if ident == "Self" {
            *ident = named(self.0, ident);
        }
    }

    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        visit_mut::visit_macro_mut(self, mac);
        mac.tokens = renamed_tokens(std::mem::take(&mut mac.tokens), self.0);
    }
}

/// The container's name, shown where `ident` was.
fn named(container: &Ident, ident: &Ident) -> Ident {
    let mut named = container.clone();
    named.set_span(ident.span());
    named
}

fn renamed_tokens(tokens: TokenStream, container: &Ident) -> TokenStream {
    tokens
        .into_iter()
        .map(|token| renamed_token(token, container))
        .collect()
}

fn renamed_token(token: TokenTree, container: &Ident) -> TokenTree {
    match token {
        TokenTree::Ident(ident) if ident == "Self" => TokenTree::Ident(named(container, &ident)),
        TokenTree::Group(group) => {
            let mut renamed =
                Group::new(group.delimiter(), renamed_tokens(group.stream(), container));
            renamed.set_span(group.span());
            TokenTree::Group(renamed)
        }
        TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => token,
    }
}
