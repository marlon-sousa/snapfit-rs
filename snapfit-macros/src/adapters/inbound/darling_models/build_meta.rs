//! Adapter: the value of `build = ...` and `leaf_build = ...` as darling reads it.

use darling::FromMeta;
use itertools::{Either, Itertools};
use quote::{ToTokens, quote};
use syn::Token;
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;

use super::super::type_inspector::compact_type_tokens;
use super::enclosable::value_inside;
use super::expressions::{single_word, ungrouped};
use crate::adapters::inbound::brackets::enclosure;
use crate::adapters::syntax::ident_word;
use crate::domain::{BracedWord, Enclosure};

mod builder_settings;
mod taken;

pub(in crate::adapters::inbound) use builder_settings::{BuilderKey, BuilderSettings};

/// The value of `build = ...` or `leaf_build = ...` as the user wrote it: a
/// bare word, `constructor(...)`, or `builder(...)` with its settings. Every
/// other shape is turned into an error when it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum BuildMeta {
    /// One of the words darling knows, with the word as written, for its span.
    Word {
        word: BuildWord,
        written: syn::Ident,
    },
    UnknownWord(syn::Ident),
    /// `builder(...)`: the word, for the span of its default functions, and
    /// its settings as written.
    Builder {
        word: syn::Ident,
        settings: Vec<syn::Expr>,
    },
    Constructor(FunctionNameMeta),
    /// `build(...)`, `build[...]` or `build{...}`: the brackets, and the
    /// build they hold, when they hold one expression.
    Enclosed {
        enclosure: Enclosure,
        inside: Option<Box<BuildMeta>>,
    },
    /// A word followed by braces, such as `constructor{open}`, which syn
    /// reads as a struct: the build word, or, when it is none that takes
    /// braces' contents, the word as written, and what the braces hold.
    Braced {
        word: Either<BracedWord, String>,
        value: String,
        /// The braces written as parentheses, read as a build, when they
        /// read as one.
        as_call: Option<Box<BuildMeta>>,
    },
    Quoted(String),
    Invalid(String),
    /// `build` or `leaf_build` with no value.
    Bare,
}

/// The bare words `build` and `leaf_build` take, matched by darling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromMeta)]
#[darling(rename_all = "snake_case")]
pub(in crate::adapters::inbound) enum BuildWord {
    Default,
    Factory,
    Builder,
    /// `constructor` without the function's name in brackets.
    Constructor,
}

impl FromMeta for BuildMeta {
    /// Every shape is read here, brackets after the setting's word included.
    fn from_meta(meta: &syn::Meta) -> darling::Result<Self> {
        Ok(match meta {
            syn::Meta::Path(_) => Self::Bare,
            syn::Meta::List(list) => Self::Enclosed {
                enclosure: enclosure(&list.delimiter),
                inside: value_inside(list).map(Box::new),
            },
            syn::Meta::NameValue(pair) => Self::read(&pair.value),
        })
    }

    fn from_expr(expr: &syn::Expr) -> darling::Result<Self> {
        Ok(Self::read(expr))
    }
}

impl BuildMeta {
    fn read(expr: &syn::Expr) -> Self {
        let expr = ungrouped(expr);
        match expr {
            syn::Expr::Path(_) => match single_word(expr) {
                Some(written) => Self::from_written(written),
                None => Self::Invalid(quote!(#expr).to_string()),
            },
            syn::Expr::Call(call) => Self::from_call(call),
            syn::Expr::Struct(braced) if braced.rest.is_none() => Self::from_braces(braced),
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => Self::Quoted(text.value()),
            other => Self::Invalid(quote!(#other).to_string()),
        }
    }

    fn from_written(written: &syn::Ident) -> Self {
        match word_of(written) {
            Some(word) => Self::Word {
                word,
                written: written.clone(),
            },
            None => Self::UnknownWord(written.clone()),
        }
    }

    /// A word followed by braces, such as `builder{...}`; any other struct,
    /// such as `a::b{...}`, is not a build.
    fn from_braces(braced: &syn::ExprStruct) -> Self {
        let (Some(word), None) = (braced.path.get_ident(), &braced.qself) else {
            return Self::Invalid(compact_type_tokens(braced.to_token_stream()));
        };
        let fields = &braced.fields;
        Self::Braced {
            word: match ident_word::<BracedWord>(word) {
                Some(braced) => Either::Left(braced),
                None => Either::Right(word.unraw().to_string()),
            },
            value: compact_type_tokens(fields.to_token_stream()),
            as_call: syn::parse2(quote!(#word(#fields)))
                .ok()
                .as_ref()
                .map(Self::read)
                .map(Box::new),
        }
    }

    /// `constructor(...)` or `builder(...)`; any other call is not a build.
    fn from_call(call: &syn::ExprCall) -> Self {
        let called = single_word(&call.func);
        match (called, called.and_then(word_of)) {
            (_, Some(BuildWord::Constructor)) => {
                Self::Constructor(FunctionNameMeta::from_arguments(&call.args))
            }
            (Some(word), Some(BuildWord::Builder)) => Self::Builder {
                word: word.clone(),
                settings: call.args.iter().map(ungrouped).cloned().collect(),
            },
            _ => Self::Invalid(quote!(#call).to_string()),
        }
    }
}

/// The build word darling knows by this name, if any.
fn word_of(ident: &syn::Ident) -> Option<BuildWord> {
    BuildWord::from_string(&ident.unraw().to_string()).ok()
}

/// The argument of `constructor(...)`, with the name's span when it is
/// bare. Only one bare function name (`constructor(connect)`) is accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::adapters::inbound) enum FunctionNameMeta {
    /// `constructor()`, with nothing in the brackets.
    Missing,
    Bare(syn::Ident),
    Quoted(String),
    Invalid(String),
}

impl FunctionNameMeta {
    fn from_arguments(args: &Punctuated<syn::Expr, Token![,]>) -> Self {
        match args.iter().at_most_one() {
            Ok(None) => Self::Missing,
            Ok(Some(argument)) => Self::from_argument(argument),
            Err(_) => Self::Invalid(quote!(#args).to_string()),
        }
    }

    fn from_argument(expr: &syn::Expr) -> Self {
        let expr = ungrouped(expr);
        match expr {
            syn::Expr::Path(_) => match single_word(expr) {
                Some(word) => Self::Bare(word.clone()),
                None => Self::Invalid(quote!(#expr).to_string()),
            },
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => Self::Quoted(text.value()),
            other => Self::Invalid(quote!(#other).to_string()),
        }
    }
}
