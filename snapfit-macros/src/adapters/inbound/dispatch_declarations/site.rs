//! Adapter: the dispatch attribute being read, and the errors about it,
//! each pointing at it. Plays the role of its parent.

use derive_new::new;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;

use super::super::type_inspector::is_buildable;
use super::super::type_inspector::{compact_type_tokens, quoted_path};
use super::super::type_key::type_key;
use super::tokens::{Head, bracketed, entry};
use crate::adapters::syntax::NamedType;
use crate::domain::{
    AttributePosition, DispatchAttributeKind, DomainErrors, StaticDispatchProblem, TypeName,
    Unreadability, Variant,
};

#[derive(new, Debug, Clone, Copy)]
pub(super) struct Site {
    pub(super) position: AttributePosition,
    kind: DispatchAttributeKind,
}

impl Site {
    /// The trait and the name it declares, with nothing after the name.
    pub(super) fn named(self, head: Head) -> Result<(syn::Path, syn::Ident), DomainErrors> {
        let Head {
            trait_path,
            name,
            rest,
        } = head;
        let name = name.ok_or_else(|| {
            DomainErrors::from(StaticDispatchProblem::WithoutName {
                position: self.position,
            })
        })?;
        let name = self.single_name(&name);
        let after = if rest.is_empty() {
            Ok(())
        } else {
            Err(self.unreadable(Unreadability::AfterName(compact_type_tokens(rest))))
        };
        DomainErrors::join(name, after, |name, ()| (trait_path, name))
    }

    /// The name of a dispatched type, which is a single identifier.
    pub(super) fn single_name(self, path: &syn::Path) -> Result<syn::Ident, DomainErrors> {
        path.get_ident().cloned().ok_or_else(|| {
            DomainErrors::from(StaticDispatchProblem::NameAsPath {
                position: self.position,
                kind: self.kind,
                written: quoted_path(path),
            })
        })
    }

    /// Every type of a list in square brackets, or every entry that is no type.
    pub(super) fn type_list(
        self,
        value: TokenStream,
    ) -> Result<Vec<Variant<NamedType>>, DomainErrors> {
        let inner = bracketed(value.clone()).ok_or_else(|| {
            DomainErrors::from(StaticDispatchProblem::NotAList {
                position: self.position,
                kind: self.kind,
                written: compact_type_tokens(value),
            })
        })?;
        let parser = Punctuated::<TokenStream, syn::Token![,]>::parse_terminated_with;
        let entries = (|input: ParseStream<'_>| parser(input, entry))
            .parse2(inner)
            .map_err(|error| self.syn_error(&error))?;
        DomainErrors::collect(entries.into_iter().map(|written| self.variant(written)))
    }

    fn variant(self, written: TokenStream) -> Result<Variant<NamedType>, DomainErrors> {
        if written.is_empty() {
            return Err(self.unreadable(Unreadability::EmptyEntry));
        }
        let ty = syn::parse2::<syn::Type>(written.clone())
            .ok()
            .filter(is_buildable);
        let written = compact_type_tokens(written);
        let Some(ty) = ty else {
            return Err(StaticDispatchProblem::NotAType {
                position: self.position,
                kind: self.kind,
                written,
            }
            .into());
        };
        let key = type_key(ty.to_token_stream());
        // The container's own allows hold in every item written from it.
        let named = NamedType {
            ty,
            allows: Vec::new(),
        };
        Ok(Variant::new(TypeName::new(written)?, key, named))
    }

    pub(super) fn unreadable(self, problem: Unreadability) -> DomainErrors {
        DomainErrors::from(StaticDispatchProblem::Unreadable {
            position: self.position,
            kind: self.kind,
            problem,
        })
    }

    pub(super) fn syn_error(self, error: &syn::Error) -> DomainErrors {
        self.unreadable(Unreadability::Syn(error.to_string()))
    }

    pub(super) fn unknown_setting(self, written: String) -> DomainErrors {
        DomainErrors::from(StaticDispatchProblem::UnknownSetting {
            position: self.position,
            written,
        })
    }

    pub(super) fn without_list(self, name: &TypeName) -> DomainErrors {
        DomainErrors::from(StaticDispatchProblem::WithoutList {
            position: self.position,
            name: name.clone(),
        })
    }
}
