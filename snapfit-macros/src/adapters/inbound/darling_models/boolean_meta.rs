//! Adapter: the value of a setting that takes `true` or `false`, such as
//! `fallible = ...`, `async = ...` or `concurrent_build = ...`, as darling reads it.

use darling::FromMeta;

use super::super::type_inspector::quoted_expr;
use super::expressions::ungrouped;
use crate::adapters::inbound::brackets::enclosure;
use crate::domain::Enclosure;

/// `<setting> = true`, with the setting's word for its span, `<setting> =
/// false`, or the shape it was written in instead, refused when it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum BooleanMeta {
    True(syn::Ident),
    False,
    /// The setting with no value.
    Bare,
    /// `<setting>(...)`, `<setting>[...]` or `<setting>{...}`, in the
    /// brackets written.
    Enclosed(Enclosure),
    /// A value other than `true` or `false`, as written.
    NotABoolean(String),
}

impl FromMeta for BooleanMeta {
    /// Every shape is read here, so that a bare word is not taken as `true`,
    /// as darling takes it for a `bool`.
    fn from_meta(meta: &syn::Meta) -> darling::Result<Self> {
        Ok(match meta {
            syn::Meta::Path(_) => Self::Bare,
            syn::Meta::List(list) => Self::Enclosed(enclosure(&list.delimiter)),
            syn::Meta::NameValue(pair) => Self::from_value(&pair.path, ungrouped(&pair.value)),
        })
    }
}

impl BooleanMeta {
    fn from_value(path: &syn::Path, value: &syn::Expr) -> Self {
        match (path.get_ident(), value) {
            (
                Some(word),
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Bool(boolean),
                    ..
                }),
            ) if boolean.value => Self::True(word.clone()),
            (
                _,
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Bool(syn::LitBool { value: false, .. }),
                    ..
                }),
            ) => Self::False,
            _ => Self::NotABoolean(quoted_expr(value)),
        }
    }
}
