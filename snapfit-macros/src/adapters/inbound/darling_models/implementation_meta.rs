//! Adapter: the value of each `implementation` and `implementations`
//! setting of a field attribute, read apart from the settings darling reads.

use proc_macro2::{TokenStream, TokenTree};
use strum::EnumIs;
use syn::parse::discouraged::Speculative;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::super::brackets::{BracketedValue, listed_within, one_list, value_in_brackets};
use super::super::type_inspector::{compact_type_tokens, is_buildable};
use super::type_entry::{EnclosedEntry, TypeEntry, ends_setting, entry_value, one_type};
use crate::domain::{Enclosed, EnclosedList, ListEntries};

/// One `implementation` or `implementations` setting: which of the two
/// words, and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct ImplementationMeta {
    pub(in crate::adapters::inbound) key: ImplementationKey,
    pub(in crate::adapters::inbound) value: ImplementationValue,
}

/// Which of the two words a setting is written with.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum ImplementationKey {
    /// `implementation`, the one type the container builds.
    One,
    /// `implementations`, the types a factory may return.
    Several,
}

/// A setting's value: a type, a list of types in square brackets, or
/// brackets right after the word holding lists or an array's contents,
/// such as the `([Postgres])` of `implementations([Postgres])` or the
/// `{u8; 4}` of `implementations{u8; 4}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum ImplementationValue {
    One(TypeEntry),
    List(Vec<TypeEntry>),
    EnclosedList {
        list: EnclosedList,
        /// The entries of the one list the brackets hold, read as those
        /// of a list after `=`, when it reads and holds some.
        listed: Option<Vec<TypeEntry>>,
    },
    /// Types written in brackets right after the word that make no list
    /// in square brackets, such as the `{Disk, Memory}` of
    /// `implementations{Disk, Memory}`, with what they hold read as the
    /// entries of a list after `=`, when they read as some.
    EnclosedTypes {
        entry: EnclosedEntry,
        listed: Option<Vec<TypeEntry>>,
    },
}

impl ImplementationMeta {
    /// The value after the word `key` was read with: in brackets, after
    /// `=`, a list when it is one pair of square brackets, or none.
    pub(super) fn parse_value(key: ImplementationKey, input: ParseStream<'_>) -> syn::Result<Self> {
        let value = match input.peek(syn::Token![=]) && is_a_list(input) {
            true => {
                input.parse::<syn::Token![=]>()?;
                list_value(input)?
            }
            false => match enclosed_list(input)? {
                Some(value) => value,
                None => one_value(input)?,
            },
        };
        Ok(Self { key, value })
    }
}

/// Lists in square brackets, or an array's contents, written in brackets
/// right after the word, with the entries of the one list, if that is
/// what follows, also read as those of a list after `=`; otherwise
/// nothing is read.
fn enclosed_list(input: ParseStream<'_>) -> syn::Result<Option<ImplementationValue>> {
    let ahead = input.fork();
    let Some(BracketedValue { enclosure, tokens }) = value_in_brackets(&ahead)? else {
        return Ok(None);
    };
    let Some(entries) = listed_within(&tokens) else {
        return Ok(None);
    };
    let one_list = one_list(&tokens);
    let listed = one_list
        .clone()
        .and_then(read_entries)
        .and_then(holding_some);
    let entries = match (entries, one_list) {
        (ListEntries::Written(_), Some(listed)) if !lists_buildable_types(listed.clone()) => {
            ListEntries::Untaken
        }
        (entries, _) => entries,
    };
    input.advance_to(&ahead);
    let written = Enclosed {
        enclosure,
        value: compact_type_tokens(tokens),
    };
    Ok(Some(ImplementationValue::EnclosedList {
        list: EnclosedList { written, entries },
        listed,
    }))
}

/// One type, or brackets right after the word holding types, with what
/// they hold read as the entries of a list after `=`.
fn one_value(input: ParseStream<'_>) -> syn::Result<ImplementationValue> {
    let listed = value_in_brackets(&input.fork())?.and_then(listed_in_brackets);
    Ok(match one_type(input, is_buildable)? {
        TypeEntry::Enclosed(entry) => ImplementationValue::EnclosedTypes { entry, listed },
        entry => ImplementationValue::One(entry),
    })
}

/// What brackets hold, read as `listed` reads them.
fn listed_in_brackets(BracketedValue { tokens, .. }: BracketedValue) -> Option<Vec<TypeEntry>> {
    listed(tokens)
}

/// `tokens` read as the entries of a list after `=`, none when they read
/// as no list or as one with no entry, which `implementations = []`
/// refuses.
fn listed(tokens: TokenStream) -> Option<Vec<TypeEntry>> {
    read_entries(tokens).and_then(holding_some)
}

fn holding_some(entries: Vec<TypeEntry>) -> Option<Vec<TypeEntry>> {
    (!entries.is_empty()).then_some(entries)
}

/// `listed` read as the entries of a list after `=`, or none when they
/// read as no list.
fn read_entries(listed: TokenStream) -> Option<Vec<TypeEntry>> {
    listed_entries.parse2(listed).ok()
}

/// Whether `listed` reads as types between commas, each of which the
/// container can build, unlike `dyn Reader`.
fn lists_buildable_types(listed: TokenStream) -> bool {
    Punctuated::<syn::Type, syn::Token![,]>::parse_terminated
        .parse2(listed)
        .is_ok_and(holds_only_buildable_types)
}

fn holds_only_buildable_types(types: Punctuated<syn::Type, syn::Token![,]>) -> bool {
    types.iter().all(is_buildable)
}

fn list_value(input: ParseStream<'_>) -> syn::Result<ImplementationValue> {
    let inner;
    syn::bracketed!(inner in input);
    Ok(ImplementationValue::List(listed_entries(&inner)?))
}

fn listed_entries(input: ParseStream<'_>) -> syn::Result<Vec<TypeEntry>> {
    let entries = input.parse_terminated(listed_entry, syn::Token![,])?;
    Ok(entries.into_iter().collect())
}

fn listed_entry(input: ParseStream<'_>) -> syn::Result<TypeEntry> {
    entry_value(input, is_buildable)
}

/// Whether what follows `=` is one pair of square brackets that ends the setting.
fn is_a_list(input: ParseStream<'_>) -> bool {
    let fork = input.fork();
    fork.parse::<syn::Token![=]>().is_ok()
        && fork.peek(syn::token::Bracket)
        && fork.parse::<TokenTree>().is_ok()
        && ends_setting(&fork)
}
