//! Adapter: the value of `introspection = ...` on `#[container]`, as darling
//! reads it.

use darling::FromMeta;

use super::super::type_inspector::quoted_expr;
use super::expressions::ungrouped;
use crate::domain::Introspection;

/// `introspection` alone, taken as on, as darling took it for a `bool`;
/// `true` or `false`, also in quotes; or any other value, as written,
/// refused when it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum IntrospectionMeta {
    Written(Introspection),
    NotABoolean(String),
}

impl FromMeta for IntrospectionMeta {
    fn from_word() -> darling::Result<Self> {
        Ok(Self::Written(Introspection::On))
    }

    fn from_expr(expr: &syn::Expr) -> darling::Result<Self> {
        let expr = ungrouped(expr);
        let written = match expr {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Bool(value),
                ..
            }) => Some(value.value),
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => text.value().parse().ok(),
            _ => None,
        };
        Ok(match written {
            Some(on) => Self::Written(introspection(on)),
            None => Self::NotABoolean(quoted_expr(expr)),
        })
    }
}

fn introspection(on: bool) -> Introspection {
    if on {
        Introspection::On
    } else {
        Introspection::Off
    }
}
