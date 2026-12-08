//! Adapter: the value of a setting that takes a type, such as
//! `implementation` or `context`, which darling cannot read, as written.

use proc_macro2::{TokenStream, TokenTree};
use quote::quote;
use syn::parse::ParseStream;

use super::super::type_inspector::compact_type_tokens;

/// One type a setting names, or the shape it was written in instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum TypeEntry {
    Type(syn::Type),
    /// The setting with no type: bare, or with an empty value.
    Bare,
    /// The setting's word followed by parentheses, with what they hold.
    InParentheses(String),
    /// A quoted value, with the string's own text.
    Quoted(String),
    /// A value that is no type the setting takes, as written.
    NotAType(String),
}

/// Whether a setting takes a type, such as one with no `impl Trait` in it.
pub(super) type Accepts = fn(&syn::Type) -> bool;

/// The value of a setting whose word was just read and which takes one
/// type: in parentheses, after `=`, or none.
pub(super) fn one_type(input: ParseStream<'_>, accepts: Accepts) -> syn::Result<TypeEntry> {
    if input.peek(syn::token::Paren) {
        let inner;
        syn::parenthesized!(inner in input);
        Ok(in_parentheses(inner.parse()?))
    } else if input.parse::<Option<syn::Token![=]>>()?.is_some() {
        entry_value(input, accepts)
    } else {
        Ok(TypeEntry::Bare)
    }
}

/// What the parentheses after the setting's word hold.
pub(super) fn in_parentheses(tokens: TokenStream) -> TypeEntry {
    if tokens.is_empty() {
        TypeEntry::Bare
    } else {
        TypeEntry::InParentheses(compact_type_tokens(tokens))
    }
}

/// One type, up to the next comma.
pub(super) fn entry_value(input: ParseStream<'_>, accepts: Accepts) -> syn::Result<TypeEntry> {
    if let Some(quoted) = input.parse::<Option<syn::LitStr>>()? {
        return Ok(match quoted.value() {
            text if text.trim().is_empty() => TypeEntry::Bare,
            text => TypeEntry::Quoted(text),
        });
    }
    if reads_as_a_whole_type(input) {
        let ty: syn::Type = input.parse()?;
        return Ok(match accepts(&ty) {
            true => TypeEntry::Type(ty),
            false => not_a_type(quote!(#ty)),
        });
    }
    rest_of_setting(input).map(not_a_type)
}

/// Whether the value is one type that ends the setting, so that a comma
/// inside it, as in `HashMap<_, String>`, is not read as the setting's end.
fn reads_as_a_whole_type(input: ParseStream<'_>) -> bool {
    let fork = input.fork();
    fork.parse::<syn::Type>().is_ok() && ends_setting(&fork)
}

fn not_a_type(written: TokenStream) -> TypeEntry {
    if written.is_empty() {
        TypeEntry::Bare
    } else {
        TypeEntry::NotAType(compact_type_tokens(written))
    }
}

pub(super) fn ends_setting(input: ParseStream<'_>) -> bool {
    input.is_empty() || input.peek(syn::Token![,])
}

/// The tokens up to the next setting, as written.
fn rest_of_setting(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    let mut written = TokenStream::new();
    while !ends_setting(input) {
        written.extend([input.parse::<TokenTree>()?]);
    }
    Ok(written)
}
