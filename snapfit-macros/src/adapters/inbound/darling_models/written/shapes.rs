//! Adapter: a setting syn cannot read, in a shape snapfit can name, such
//! as `context[Config] = Config` or `build = builder{start = open}`. Plays
//! the role of its parent.

use std::str::FromStr;

use darling::FromMeta;
use proc_macro2::TokenStream;
use quote::quote;
use syn::Token;
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};

use super::super::super::brackets::{BracketedValue, value_in_brackets};
use super::super::super::type_inspector::compact_type_tokens;
use super::super::build_meta::BuildMeta;
use crate::adapters::syntax::ident_word;
use crate::domain::{
    ArgumentProblem, BracedWord, BuildSetting, Enclosed, ListedSetting, SettingList, ShapeProblem,
};

/// What is wrong with `setting`, written in `list`, when snapfit can name
/// it.
pub(super) fn refused_shape(setting: &TokenStream, list: SettingList) -> Option<ArgumentProblem> {
    let shape = enclosed_and_assigned
        .parse2(setting.clone())
        .or_else(|_| build_in_braces.parse2(setting.clone()))
        .ok()?;
    Some(ArgumentProblem::Shape(Box::new(taken_in(shape, list))))
}

/// `shape`, or, when it names a setting `list` does not take, so that
/// what it asks to write would be refused next, that setting not taken.
fn taken_in(shape: ShapeProblem, list: SettingList) -> ShapeProblem {
    let not_taken = match &shape {
        ShapeProblem::DefaultsAssigned { .. } | ShapeProblem::DefaultsBeforeNothing { .. }
            if list != SettingList::Container =>
        {
            Some(ListedSetting::FieldDefaults)
        }
        ShapeProblem::BuildInBraces { setting, .. }
        | ShapeProblem::NoBuildInBraces { setting, .. }
            if !setting.is_taken_in(list) =>
        {
            Some(ListedSetting::Build(*setting))
        }
        _ => None,
    };
    match (not_taken, list) {
        (Some(ListedSetting::Build(BuildSetting::LeafBuild)), SettingList::Container) => {
            ShapeProblem::LeafBuildOutsideDefaults
        }
        (Some(setting), _) => ShapeProblem::NotTaken { setting, list },
        (None, _) => shape,
    }
}

/// `<setting>(...) = <value>`, in any brackets, and `field_defaults` or a
/// missing value told apart, since what to write differs.
fn enclosed_and_assigned(input: ParseStream<'_>) -> syn::Result<ShapeProblem> {
    let setting = input.call(syn::Ident::parse_any)?.unraw().to_string();
    let Some(BracketedValue { enclosure, tokens }) = value_in_brackets(input)? else {
        return Err(input.error("expected brackets after the setting's word"));
    };
    equals_sign(input)?;
    let enclosed = Enclosed {
        enclosure,
        value: compact_type_tokens(tokens),
    };
    let value = compact_type_tokens(input.parse()?);
    Ok(match (setting.as_str(), value.is_empty()) {
        ("field_defaults", true) => ShapeProblem::DefaultsBeforeNothing { enclosed },
        ("field_defaults", false) => ShapeProblem::DefaultsAssigned { enclosed, value },
        (_, true) => ShapeProblem::EnclosedBeforeNothing { setting, enclosed },
        (_, false) => ShapeProblem::EnclosedAndAssigned {
            setting,
            enclosed,
            value,
        },
    })
}

/// `build = <word>{...}` or `leaf_build = <word>{...}`: in parentheses
/// for `builder` or `constructor`, and no way of building for any other
/// word.
fn build_in_braces(input: ParseStream<'_>) -> syn::Result<ShapeProblem> {
    let setting = known_word::<BuildSetting>(input)?;
    equals_sign(input)?;
    let written = input.call(syn::Ident::parse_any)?;
    let inside;
    syn::braced!(inside in input);
    let value: TokenStream = inside.parse()?;
    let Some(word) = ident_word::<BracedWord>(&written) else {
        return Ok(ShapeProblem::NoBuildInBraces {
            setting,
            word: written.unraw().to_string(),
            value: compact_type_tokens(value),
        });
    };
    let plain = syn::Ident::new(&word.to_string(), written.span());
    let as_call = quote!(#plain(#value));
    Ok(ShapeProblem::BuildInBraces {
        setting,
        word,
        value: compact_type_tokens(value),
        suggested: taken_build(setting, &as_call).then(|| compact_type_tokens(as_call)),
    })
}

/// A lone `=`, not the first character of `==` or `=>`.
fn equals_sign(input: ParseStream<'_>) -> syn::Result<()> {
    if input.peek(Token![==]) || input.peek(Token![=>]) {
        return Err(input.error("expected a lone equals sign"));
    }
    input.parse::<Token![=]>().map(drop)
}

/// The word ahead, as one of `W`.
fn known_word<W: FromStr>(input: ParseStream<'_>) -> syn::Result<W> {
    let written = input.call(syn::Ident::parse_any)?;
    ident_word(&written).ok_or_else(|| syn::Error::new(written.span(), "expected a known word"))
}

/// Whether `build`, read as a build, is one `setting` takes.
fn taken_build(setting: BuildSetting, build: &TokenStream) -> bool {
    let Ok(expr) = syn::parse2::<syn::Expr>(build.clone()) else {
        return false;
    };
    BuildMeta::from_expr(&expr).is_ok_and(|read| read.is_taken_by(setting))
}

#[cfg(test)]
mod tests;
