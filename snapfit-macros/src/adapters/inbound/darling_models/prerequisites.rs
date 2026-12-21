//! Adapter: the entries of `deps = [...]` as darling reads them.

use darling::FromMeta;
use itertools::Itertools;
use quote::{ToTokens, quote};
use syn::ext::IdentExt;

use super::super::type_inspector::{compact_value_tokens, quoted_expr, quoted_path};
use super::expressions::{single_word, ungrouped};
use crate::adapters::inbound::brackets::{enclosure, entries_to_list, field_entries};
use crate::adapters::syntax::is_word;
use crate::domain::{ArgumentProblem, Enclosed, EnclosedList, ListEntries};

/// Each entry of `deps = [...]` in the order written, or what is wrong with
/// it, then the brackets written right after `deps` instead, whose entries
/// were read as those of `deps = [...]`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) struct PrerequisiteList(
    pub(in crate::adapters::inbound) Vec<PrerequisiteEntry>,
    pub(in crate::adapters::inbound) Option<EnclosedList>,
);

/// One entry of `deps = [...]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum PrerequisiteMeta {
    /// Another field of the same container, with the word it is written as,
    /// with its span, when it is one.
    Sibling {
        name: String,
        word: Option<syn::Ident>,
    },
    /// `label = name`: another field of the same container, passed to the
    /// builder setter `label`.
    Labelled { label: syn::Ident, name: String },
    /// `parent(name)`, a dependency of the parent container.
    Parent(String),
}

pub(in crate::adapters::inbound) type PrerequisiteEntry = Result<PrerequisiteMeta, ArgumentProblem>;

impl FromMeta for PrerequisiteList {
    /// The entries of `deps = [...]`; the entries `deps(...)`, `deps[...]`
    /// and `deps{...}` hold, when they read as those of `deps = [...]`,
    /// with their brackets; or the refusal of any other form.
    fn from_meta(meta: &syn::Meta) -> darling::Result<Self> {
        Ok(match meta {
            syn::Meta::Path(_) => Self::refusing("deps"),
            syn::Meta::List(list) => Self::enclosed(list),
            syn::Meta::NameValue(pair) => Self::from_value(&pair.value),
        })
    }
}

impl PrerequisiteList {
    fn from_value(expr: &syn::Expr) -> Self {
        match ungrouped(expr) {
            syn::Expr::Array(array) => Self(entries_of(array), None),
            other => Self::refusing(&format!("deps = {}", quoted_expr(other))),
        }
    }

    /// The entries brackets right after `deps` hold, read as those of
    /// `deps = [...]` when they read as its entries, with the brackets;
    /// brackets holding lists that make no one list, an array's contents,
    /// or what reads as no entries, are only refused.
    fn enclosed(list: &syn::MetaList) -> Self {
        let written = Enclosed {
            enclosure: enclosure(&list.delimiter),
            value: written(&list.tokens),
        };
        match (
            field_entries(&list.tokens),
            listed_entries(entries_to_list(&list.tokens)),
        ) {
            (entries @ ListEntries::Written(_), Some(read)) => {
                Self(read, Some(EnclosedList { written, entries }))
            }
            (ListEntries::Written(_), None) => {
                Self::refused(enclosed_refusal(written, ListEntries::Untaken))
            }
            (entries @ (ListEntries::Nested | ListEntries::Array | ListEntries::Untaken), _) => {
                Self::refused(enclosed_refusal(written, entries))
            }
        }
    }

    fn refusing(written: &str) -> Self {
        Self::refused(ArgumentProblem::DepsNotAList(written.to_string()))
    }

    /// `deps` with no entry to read, only `problem`.
    fn refused(problem: ArgumentProblem) -> Self {
        Self(vec![Err(problem)], None)
    }
}

impl PrerequisiteMeta {
    pub(in crate::adapters::inbound) fn into_name(self) -> String {
        match self {
            Self::Sibling { name, .. } | Self::Labelled { name, .. } | Self::Parent(name) => name,
        }
    }

    fn sibling(path: &syn::Path) -> Self {
        Self::Sibling {
            name: path
                .get_ident()
                .map_or_else(|| quoted_path(path), name_of_word),
            word: path.get_ident().cloned(),
        }
    }

    fn quoted_sibling(lit: &syn::LitStr) -> Self {
        let word: Option<syn::Ident> = lit.parse().ok();
        Self::Sibling {
            name: word.as_ref().map_or_else(|| lit.value(), name_of_word),
            word,
        }
    }

    /// `label = name`, both single words, or the problem with the whole entry.
    fn labelled(
        label: Option<&syn::Ident>,
        name: Option<&syn::Ident>,
        entry: &syn::Expr,
    ) -> PrerequisiteEntry {
        match (label, name) {
            (Some(label), Some(name)) => Ok(Self::Labelled {
                label: label.clone(),
                name: name_of_word(name),
            }),
            _ => Err(ArgumentProblem::NotALabel(quoted_expr(entry))),
        }
    }
}

/// The name a word stands for, without the `r#` of a raw identifier, which
/// Rust reads as the same identifier.
fn name_of_word(word: &syn::Ident) -> String {
    word.unraw().to_string()
}

fn entry_of_expr(expr: &syn::Expr) -> PrerequisiteEntry {
    let expr = ungrouped(expr);
    match expr {
        syn::Expr::Path(path) => Ok(PrerequisiteMeta::sibling(&path.path)),
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(lit),
            ..
        }) => Ok(PrerequisiteMeta::quoted_sibling(lit)),
        syn::Expr::Assign(assign) => {
            PrerequisiteMeta::labelled(single_word(&assign.left), single_word(&assign.right), expr)
        }
        syn::Expr::Call(call)
            if single_word(&call.func).is_some_and(|word| is_word(word, "parent")) =>
        {
            parent_entry(call)
        }
        other => Err(ArgumentProblem::NotAField(quoted_expr(other))),
    }
}

/// `parent(name)` with exactly one name, which may be a path.
fn parent_entry(call: &syn::ExprCall) -> PrerequisiteEntry {
    match call.args.iter().exactly_one().map(ungrouped) {
        Ok(argument @ syn::Expr::Path(_)) => Ok(PrerequisiteMeta::Parent(quoted_expr(argument))),
        _ => Err(ArgumentProblem::NotAParentDependency(quoted_expr(
            &syn::Expr::Call(call.clone()),
        ))),
    }
}

fn enclosed_refusal(written: Enclosed, entries: ListEntries) -> ArgumentProblem {
    ArgumentProblem::DepsEnclosed(Box::new(EnclosedList { written, entries }))
}

/// The entries of `deps = [...]` that `listed` would be between its square
/// brackets, or none when they read as no list.
fn listed_entries(listed: proc_macro2::TokenStream) -> Option<Vec<PrerequisiteEntry>> {
    syn::parse2::<syn::ExprArray>(quote!([#listed]))
        .ok()
        .as_ref()
        .map(entries_of)
}

fn entries_of(array: &syn::ExprArray) -> Vec<PrerequisiteEntry> {
    array.elems.iter().map(entry_of_expr).collect()
}

/// The tokens of a value as the user wrote them, for a message.
fn written(tokens: impl ToTokens) -> String {
    compact_value_tokens(tokens.to_token_stream())
}
