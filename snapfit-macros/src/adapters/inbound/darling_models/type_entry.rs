//! Adapter: the value of a setting that takes a type, such as
//! `implementation` or `context`, which darling cannot read, as written.

use proc_macro2::TokenStream;
use strum::EnumIs;
use syn::parse::ParseStream;

use super::super::type_inspector::{compact_type_tokens, quoted_type};
use super::super::unread_type::to_next_comma;
use crate::adapters::inbound::brackets::{BracketedValue, value_in_brackets};
use crate::adapters::syntax::{reads_to_its_end, type_value};
use crate::domain::{Enclosed, EnclosedType};

mod contents;
mod suggestion;

pub(in crate::adapters::inbound) use contents::EnclosedEntry;
use suggestion::suggested_type;

/// One type a setting names, or the shape it was written in instead.
#[derive(EnumIs, Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum TypeEntry {
    Type(syn::Type),
    /// The setting with no type: bare, with an empty value after `=`, or,
    /// once read by `empty_as_bare`, with empty brackets.
    Bare,
    /// The setting's word followed by brackets, with what they hold, which
    /// may be nothing, the type to write after `=` instead, and what they
    /// hold read as the value after `=`.
    Enclosed(EnclosedEntry),
    /// A quoted value, with the string's own text.
    Quoted(String),
    /// A quoted value with nothing but whitespace in it, such as `""`, which
    /// a setting that takes one type reads as no type.
    BlankQuote,
    /// A value that is no type the setting takes, as written.
    NotAType(String),
}

impl TypeEntry {
    /// The entry, with empty brackets read as no type, for a setting whose
    /// type they would hold.
    pub(in crate::adapters::inbound) fn empty_as_bare(self) -> Self {
        match self {
            Self::Enclosed(EnclosedEntry {
                written: EnclosedType { written, .. },
                ..
            }) if written.value.is_empty() => Self::Bare,
            other => other,
        }
    }
}

/// Whether a setting takes a type, such as one with no `impl Trait` in it.
pub(super) type Accepts = fn(&syn::Type) -> bool;

/// The value of a setting whose word was just read and which takes one
/// type: in brackets, after `=`, or none.
pub(super) fn one_type(input: ParseStream<'_>, accepts: Accepts) -> syn::Result<TypeEntry> {
    if let Some(group) = value_in_brackets(input)? {
        Ok(enclosed(group, accepts))
    } else if input.parse::<Option<syn::Token![=]>>()?.is_some() {
        entry_value(input, accepts)
    } else {
        Ok(TypeEntry::Bare)
    }
}

/// What the brackets right after the setting's word hold, with the
/// brackets, also when they hold nothing.
fn enclosed(BracketedValue { enclosure, tokens }: BracketedValue, accepts: Accepts) -> TypeEntry {
    let written = EnclosedType {
        suggested: suggested_type(&tokens, accepts),
        written: Enclosed {
            enclosure,
            value: compact_type_tokens(tokens.clone()),
        },
    };
    TypeEntry::Enclosed(EnclosedEntry::read(written, &tokens, accepts))
}

/// One type, up to the next comma.
pub(super) fn entry_value(input: ParseStream<'_>, accepts: Accepts) -> syn::Result<TypeEntry> {
    if let Some(quoted) = input.parse::<Option<syn::LitStr>>()? {
        return Ok(match quoted.value() {
            text if text.trim().is_empty() => TypeEntry::BlankQuote,
            text => TypeEntry::Quoted(text),
        });
    }
    if reads_to_its_end(input, type_value) {
        let ty: syn::Type = input.parse()?;
        return Ok(match accepts(&ty) {
            true => TypeEntry::Type(ty),
            false => TypeEntry::NotAType(quoted_type(&ty)),
        });
    }
    to_next_comma(input).map(not_a_type)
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
