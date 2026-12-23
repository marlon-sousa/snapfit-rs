//! Adapter: what the field's syn type says about building it, as facts for the domain.

use itertools::Itertools;
use proc_macro2::{TokenStream, TokenTree};
use quote::quote;
use syn::ext::IdentExt;
use syn::visit::Visit;

use crate::adapters::syntax::is_word;
use crate::domain::{TypeName, TypeShape, WrittenType};

use trait_objects::{Depth, trait_object_depth};

mod spelling;
mod trait_objects;
mod type_macro;

pub(super) use spelling::type_spelling;
pub(super) use type_macro::{compact_with_macros, type_macro_in};

#[cfg(test)]
mod tests;

pub(super) fn compact_type_tokens(tokens: TokenStream) -> String {
    let mut text = tokens
        .to_string()
        .replace(" :: ", "::")
        .replace(" < ", "<")
        .replace(" <", "<")
        .replace("< ", "<")
        .replace(" ,", ",")
        .replace(" ; ", "; ")
        .replace("& ", "&")
        .replace("* ", "*")
        .replace("( ", "(")
        .replace(" )", ")");
    while text.contains(" >") {
        text = text.replace(" >", ">");
    }
    let mut pieces = text.trim().split(" (");
    let first = pieces.next().unwrap_or_default().to_owned();
    pieces.fold(first, joined_at_parenthesis)
}

/// `before` and `after`, joined at a `(` the space before which is kept
/// only after a comma, an arrow, `=`, a lifetime, `mut` or `const`, so that
/// `Fn (u8)` reads `Fn(u8)` and `&'a (u8, u16)` keeps its space.
fn joined_at_parenthesis(before: String, after: &str) -> String {
    let word = before.rsplit(' ').next().unwrap_or_default();
    let bare = word.trim_start_matches(['&', '*']);
    let keeps_space = bare.starts_with('\'')
        || word.ends_with([',', '='])
        || word.ends_with("->")
        || matches!(bare, "mut" | "const");
    let parenthesis = if keeps_space { " (" } else { "(" };
    before + parenthesis + after
}

/// What building a value of `ty` has to know: whether its value, once the
/// field's own `Arc` is set aside, is a trait object, which has no
/// constructor, or only keeps one deeper in its type arguments.
pub(super) fn type_shape(ty: &syn::Type) -> TypeShape {
    let arc_inner = arc_inner_type(ty);
    let value = arc_inner.unwrap_or(ty);
    match (arc_inner, trait_object_depth(value)) {
        (Some(_), Depth::Itself) => TypeShape::ArcTraitObject,
        (_, Depth::Itself | Depth::Argument) => TypeShape::TraitObject,
        (Some(_), Depth::Deeper) => TypeShape::ArcKeepsTraitObject,
        (None, Depth::Deeper) => TypeShape::KeepsTraitObject,
        (Some(_), Depth::Nowhere) => TypeShape::Arc,
        (None, Depth::Nowhere) => TypeShape::Value,
    }
}

/// `T` when `ty` is `Arc<T>`, `std::sync::Arc<T>`, `::std::sync::Arc<T>` or
/// `alloc::sync::Arc<T>`, also when a macro wraps it.
pub(super) fn arc_inner_type(ty: &syn::Type) -> Option<&syn::Type> {
    match ty {
        syn::Type::Path(type_path) => arc_path_inner_type(type_path),
        syn::Type::Group(group) => arc_inner_type(&group.elem),
        _ => None,
    }
}

fn arc_path_inner_type(type_path: &syn::TypePath) -> Option<&syn::Type> {
    if type_path.qself.is_some() {
        return None;
    }
    let segments: Vec<_> = type_path.path.segments.iter().collect();
    let last = segments.last()?;
    let is_arc_path = is_word(&last.ident, "Arc")
        && match segments.as_slice() {
            [_] => type_path.path.leading_colon.is_none(),
            [.., sync, _] => is_word(&sync.ident, "sync"),
            [] => false,
        };
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    match args.args.iter().exactly_one() {
        Ok(syn::GenericArgument::Type(inner)) if is_arc_path => Some(inner),
        _ => None,
    }
}

/// How the type of the field's value, once its own `Arc` is set aside, is
/// written, also when a macro wraps it.
pub(super) fn written_type(ty: &syn::Type) -> WrittenType {
    written_value(arc_inner_type(ty).unwrap_or(ty))
}

fn written_value(ty: &syn::Type) -> WrittenType {
    match ty {
        syn::Type::Path(type_path) => written_path(type_path),
        syn::Type::Group(group) => written_value(&group.elem),
        _ => WrittenType::Other,
    }
}

fn written_path(type_path: &syn::TypePath) -> WrittenType {
    let path = &type_path.path;
    let Some(last) = path.segments.last() else {
        return WrittenType::Other;
    };
    if type_path.qself.is_some() || !last.arguments.is_none() {
        return WrittenType::Other;
    }
    let Ok(name) = TypeName::new(last.ident.unraw().to_string()) else {
        return WrittenType::Other;
    };
    if path.segments.len() == 1 && path.leading_colon.is_none() {
        WrittenType::Name(name)
    } else {
        WrittenType::Path {
            last: name,
            written: compact_type_tokens(quote!(#path)),
        }
    }
}

/// A type the container can call a constructor of: not a trait object,
/// and with no `impl Trait` or `_` anywhere in it, which generated code
/// cannot name.
pub(super) fn is_buildable(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Group(group) => is_buildable(&group.elem),
        syn::Type::Paren(paren) => is_buildable(&paren.elem),
        syn::Type::TraitObject(_) => false,
        _ => names_every_type(quote!(#ty)),
    }
}

fn names_every_type(tokens: TokenStream) -> bool {
    tokens.into_iter().all(names_a_type)
}

fn names_a_type(tree: TokenTree) -> bool {
    match tree {
        TokenTree::Ident(word) => word != "impl" && word != "_",
        TokenTree::Group(group) => names_every_type(group.stream()),
        TokenTree::Punct(_) | TokenTree::Literal(_) => true,
    }
}

/// Whether `tokens` name `Self` anywhere, also inside the group a
/// `macro_rules!` puts around what it passes.
pub(super) fn names_self(tokens: TokenStream) -> bool {
    tokens.into_iter().any(is_self)
}

/// `Self`, or a group that holds it.
fn is_self(token: TokenTree) -> bool {
    match token {
        TokenTree::Ident(ident) => ident == "Self",
        TokenTree::Group(group) => names_self(group.stream()),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    }
}

/// A type generated code can name: one with no `impl Trait` or `_`
/// anywhere in it, a lifetime written `'_` aside.
pub(super) fn is_nameable(ty: &syn::Type) -> bool {
    let mut inferred = Inferred(false);
    inferred.visit_type(ty);
    !inferred.0
}

/// Whether a visited type leaves a type for the compiler to infer.
struct Inferred(bool);

impl<'ast> Visit<'ast> for Inferred {
    fn visit_type_impl_trait(&mut self, _: &'ast syn::TypeImplTrait) {
        self.0 = true;
    }

    fn visit_type_infer(&mut self, _: &'ast syn::TypeInfer) {
        self.0 = true;
    }
}
