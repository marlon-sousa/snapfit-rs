//! Adapter: the settings of an attribute, as the user wrote them between its
//! parentheses, which both adapters read. Plays the role of its parent.

use itertools::Itertools;
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{Token, parenthesized};

mod values;
mod written;

pub(crate) use values::values_listed;
use written::as_written;

/// The settings of an attribute, split at the commas between them, so that
/// one that is no `name = value` a `syn::Meta` reads, such as
/// `remote = other::Store<u32, u64>`, leaves the others readable. A setting
/// ends where syn reads it to: a name, then `= <value>` read as a type, or,
/// if it is none, as an expression, or a group in parentheses, or a group
/// in any brackets followed by `= <value>`, as in `context[A] = B`, so
/// that a comma among a type's generic arguments stays inside its setting,
/// as it does for the inbound adapter. A setting syn cannot read so ends at the
/// next comma outside a group. A trailing comma ends the last setting; any
/// other comma leaves one, even empty, after it. A setting a `macro_rules!`
/// passed as one `$setting:meta` is taken out of its invisible group, so that
/// it is underlined where the user wrote it, not inside the macro.
pub(crate) fn settings(args: &TokenStream) -> Vec<TokenStream> {
    split(args, setting).into_iter().map(ungrouped).collect()
}

/// The entries of a list, split at the commas between them, as
/// [`settings`] splits settings: an entry ends where syn reads it to as a
/// type, or, if it is none, as an expression, so that the comma of
/// `Foo<u8, u16>` stays inside its entry, and one syn cannot read ends at
/// the next comma outside a group.
pub(crate) fn entries(tokens: &TokenStream) -> Vec<TokenStream> {
    split(tokens, entry)
}

fn split(
    tokens: &TokenStream,
    piece: fn(ParseStream<'_>) -> syn::Result<TokenStream>,
) -> Vec<TokenStream> {
    let parser = Punctuated::<TokenStream, Token![,]>::parse_terminated_with;
    let read = (|input: ParseStream<'_>| parser(input, piece)).parse2(tokens.clone());
    read.into_iter().flatten().collect()
}

/// One setting, as syn reads it, or its tokens up to the next comma.
fn setting(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    read_or_raw(input, named_setting)
}

/// One entry, as syn reads it, or its tokens up to the next comma.
fn entry(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    read_or_raw(input, value)
}

/// What `read` reads, if it reads up to the next comma, or else the
/// tokens up to it.
fn read_or_raw(
    input: ParseStream<'_>,
    read: fn(ParseStream<'_>) -> syn::Result<TokenStream>,
) -> syn::Result<TokenStream> {
    if reads_to_its_end(input, read) {
        read(input)
    } else {
        std::iter::from_fn(|| next_raw_token(input)).collect()
    }
}

/// Whether `parse` reads the input up to the end of the setting or of the
/// list entry, a comma or the end of the input, without reading it. It reads
/// a copy of the tokens left, not a fork: a read that leaves tokens unread
/// inside a group, such as a type read of `(a b)`, succeeds on a fork, and
/// syn keeps the error for the end of the read, so that repeating it on the
/// input would make the whole input fail.
pub(crate) fn reads_to_its_end<T>(
    input: ParseStream<'_>,
    parse: fn(ParseStream<'_>) -> syn::Result<T>,
) -> bool {
    let left = input.fork().parse::<TokenStream>().unwrap_or_default();
    let ends = move |copy: ParseStream<'_>| {
        parse(copy)?;
        let ends = copy.is_empty() || copy.peek(Token![,]);
        copy.parse::<TokenStream>()?;
        Ok(ends)
    };
    ends.parse2(left).unwrap_or(false)
}

/// `name`, `name = <value>`, `name(...)`, or `name(...) = <value>` in any
/// brackets, with `name` a path.
fn named_setting(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    let mut tokens = name(input)?;
    if is_bracketed(input) && input.peek2(Token![=]) {
        input.parse::<TokenTree>()?.to_tokens(&mut tokens);
    }
    if input.peek(Token![=]) {
        input.parse::<Token![=]>()?.to_tokens(&mut tokens);
        value(input)?.to_tokens(&mut tokens);
    } else if input.peek(syn::token::Paren) {
        let inside;
        let parentheses = parenthesized!(inside in input);
        parentheses.surround(&mut tokens, |tokens| {
            tokens.extend(inside.parse::<TokenStream>())
        });
    }
    Ok(tokens)
}

fn is_bracketed(input: ParseStream<'_>) -> bool {
    input.peek(syn::token::Paren)
        || input.peek(syn::token::Bracket)
        || input.peek(syn::token::Brace)
}

/// The name a setting starts with, as a path whose segments may be
/// keywords, such as `crate` or `async`.
pub(crate) fn setting_path(setting: &TokenStream) -> Option<syn::Path> {
    let leading = |input: ParseStream<'_>| {
        let name = name(input)?;
        input.parse::<TokenStream>()?;
        Ok(name)
    };
    let name = leading.parse2(setting.clone()).ok()?;
    let segments = name
        .into_iter()
        .filter_map(ident_of)
        .map(syn::PathSegment::from);
    Some(syn::Path {
        leading_colon: None,
        segments: segments.collect(),
    })
}

fn ident_of(token: TokenTree) -> Option<syn::Ident> {
    match token {
        TokenTree::Ident(ident) => Some(ident),
        _ => None,
    }
}

/// A setting's name, a path whose segments may be keywords, such as `crate`.
fn name(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    let mut tokens = TokenStream::new();
    input.call(syn::Ident::parse_any)?.to_tokens(&mut tokens);
    while input.peek(Token![::]) {
        input.parse::<Token![::]>()?.to_tokens(&mut tokens);
        input.call(syn::Ident::parse_any)?.to_tokens(&mut tokens);
    }
    Ok(tokens)
}

/// A value that syn reads as a type up to the setting's end, such as
/// `other::Store<u32, fn(u8) -> u8>`, or else as an expression, such as
/// `a < b`.
fn value(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    if reads_to_its_end(input, type_value) {
        type_value(input)
    } else {
        as_written::<syn::Expr>(input)
    }
}

/// A type, as the tokens it was written with.
pub(crate) fn type_value(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    as_written::<syn::Type>(input)
}

/// The next token of a setting or a value syn cannot read, until a comma
/// outside a group.
pub(crate) fn next_raw_token(input: ParseStream<'_>) -> Option<syn::Result<TokenTree>> {
    (!input.is_empty() && !input.peek(Token![,])).then(|| input.parse())
}

/// `setting`, or what it holds when it is one invisible group.
fn ungrouped(setting: TokenStream) -> TokenStream {
    match setting.clone().into_iter().exactly_one() {
        Ok(TokenTree::Group(group)) if group.delimiter() == Delimiter::None => group.stream(),
        _ => setting,
    }
}

#[cfg(test)]
mod tests;
