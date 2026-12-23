//! Adapter: a type or a value as written, for a message to quote, and the
//! settings a message says to write. Plays the role of its parent.

mod atoms;
mod empty_entries;
mod operator;
mod printer;
mod written_order;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;

use empty_entries::without_empty_entries;
use written_order::InWrittenOrder;

use crate::adapters::syntax::{entries, settings};

/// The tokens of a type as the user would write them, such as
/// `Arc<dyn Db + Send>`, `::db::Pool` or `Iterator<Item: Clone>`, rather
/// than with a space between every two.
pub(in crate::adapters::inbound) fn compact_type_tokens(tokens: TokenStream) -> String {
    printer::written_type(tokens)
}

/// The settings of `tokens` for the user to write, without their empty
/// entries, such as the second comma of `a = 1,, b = 2`, each written on
/// its own, so that a comparison in one, as in `fallible = a < b`, leaves
/// the generic arguments of another, as in `implementation = Foo<u8>`,
/// written as a type.
pub(in crate::adapters::inbound) fn settings_to_write(tokens: &TokenStream) -> String {
    printer::written_one_by_one(settings(&without_empty_entries(tokens.clone())))
}

/// The entries of a list as the user would write them, each quoted on its
/// own, as [`settings_to_write`] writes settings.
pub(in crate::adapters::inbound) fn quoted_entries(tokens: &TokenStream) -> String {
    printer::written_one_by_one(entries(tokens))
}

/// The tokens of a value as the user would write them, such as `a < b` or
/// `Db::connect`.
pub(in crate::adapters::inbound) fn compact_value_tokens(tokens: TokenStream) -> String {
    printer::written_expression(tokens)
}

/// `ty` as the user wrote it, its generic arguments in their order.
pub(in crate::adapters::inbound) fn quoted_type(ty: &syn::Type) -> String {
    compact_type_tokens(in_written_order(ty, InWrittenOrder::visit_type_mut))
}

/// `path` as the user wrote it, its generic arguments in their order.
pub(in crate::adapters::inbound) fn quoted_path(path: &syn::Path) -> String {
    compact_type_tokens(in_written_order(path, InWrittenOrder::visit_path_mut))
}

/// `expr` as the user wrote it, the generic arguments of its paths in their
/// order.
pub(in crate::adapters::inbound) fn quoted_expr(expr: &syn::Expr) -> String {
    compact_value_tokens(in_written_order(expr, InWrittenOrder::visit_expr_mut))
}

/// The values of `list` as the user wrote them, with its commas, the
/// generic arguments of their paths in their order.
pub(in crate::adapters::inbound) fn quoted_values<P: Clone + ToTokens>(
    list: &Punctuated<syn::Expr, P>,
) -> String {
    compact_value_tokens(list_in_written_order(list, InWrittenOrder::visit_expr_mut))
}

/// The fields of braces, such as `start = open`, as the user wrote them.
pub(in crate::adapters::inbound) fn quoted_fields<P: Clone + ToTokens>(
    list: &Punctuated<syn::FieldValue, P>,
) -> String {
    compact_value_tokens(list_in_written_order(
        list,
        InWrittenOrder::visit_field_value_mut,
    ))
}

/// The tokens of `list`, each element's lifetimes where they were written.
fn list_in_written_order<T: Clone + ToTokens, P: Clone + ToTokens>(
    list: &Punctuated<T, P>,
    in_order: fn(&mut InWrittenOrder, &mut T),
) -> TokenStream {
    let mut list = list.clone();
    for element in list.iter_mut() {
        in_order(&mut InWrittenOrder, element);
    }
    list.to_token_stream()
}

/// The tokens of `node`, each lifetime among generic arguments where it
/// was written.
fn in_written_order<T: Clone + ToTokens>(
    node: &T,
    in_order: fn(&mut InWrittenOrder, &mut T),
) -> TokenStream {
    let mut node = node.clone();
    in_order(&mut InWrittenOrder, &mut node);
    node.to_token_stream()
}

#[cfg(test)]
mod tests;
