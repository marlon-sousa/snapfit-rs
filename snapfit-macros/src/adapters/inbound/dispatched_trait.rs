//! Adapter: reads `#[snapfit::static_dispatch]` and the item it is on, through
//! syn, into a dispatch attribute.

mod arguments;
mod associated_type;
mod self_use;
mod signature;
mod spanning;

#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::ext::IdentExt;

use super::type_inspector::names_self;
use crate::adapters::syntax::{
    DispatchDeclaration, TraitSyntax, is_static_dispatch_attribute, kept_allows,
};
use crate::domain::{
    Annotated, ConstantName, DispatchAttribute, DomainError, DomainErrors, ItemPosition, MacroName,
    MethodName, PlacedItem, Safety, SelfUse, TraitDeclaration, TraitItemDeclaration, TraitName,
    TypeName,
};
use arguments::arguments;
use associated_type::associated_type_shape;
use self_use::{SelfFinder, generics_name_self};
use signature::method_shape;
use spanning::spanning_generics;
use syn::visit::Visit;

type ItemDeclaration = TraitItemDeclaration<syn::TraitItemFn, syn::TraitItemType>;
type Placed = PlacedItem<syn::TraitItemFn, syn::TraitItemType>;

/// `#[snapfit::static_dispatch(args)]` on `item`.
pub(crate) fn read_dispatch_attribute(
    args: &TokenStream,
    item: &syn::Item,
) -> Result<DispatchDeclaration, DomainErrors> {
    let (arguments, runtime) = arguments(args);
    let annotated = match item {
        syn::Item::Trait(item) if item.attrs.iter().any(is_static_dispatch_attribute) => {
            Annotated::MarkedAgain(trait_name(item)?)
        }
        syn::Item::Trait(item) => Annotated::Trait(trait_declaration(item, runtime)?),
        _ => Annotated::Other,
    };
    Ok(DispatchAttribute::new(arguments, annotated))
}

fn trait_declaration(
    item: &syn::ItemTrait,
    runtime: syn::Path,
) -> Result<TraitDeclaration<TraitSyntax, syn::TraitItemFn, syn::TraitItemType>, DomainErrors> {
    let name = trait_name(item);
    let items = DomainErrors::collect(item.items.iter().enumerate().filter_map(placed_item));
    let syntax = TraitSyntax {
        item: syn::ItemTrait {
            generics: spanning_generics(item),
            ..item.clone()
        },
        supertraits: item.supertraits.iter().filter_map(supertrait).collect(),
        allows: kept_allows(&item.attrs),
        runtime,
    };
    let safety = item.unsafety.map_or(Safety::Safe, |_| Safety::Unsafe);
    DomainErrors::join(name, items, |name, items| {
        TraitDeclaration::new(name, syntax, safety, bounds(item), items)
    })
}

fn trait_name(item: &syn::ItemTrait) -> Result<TraitName, DomainErrors> {
    TraitName::new(item.ident.unraw().to_string()).map_err(DomainErrors::from)
}

/// A supertrait the dispatch types are checked against: not `?Sized`, which
/// relaxes a bound, a lifetime, which they outlive whenever their
/// implementations do, nor one that names `Self::`, which rustc checks at the
/// impl without snapfit's help.
fn supertrait(bound: &syn::TypeParamBound) -> Option<syn::TraitBound> {
    match bound {
        syn::TypeParamBound::Trait(bound)
            if matches!(bound.modifier, syn::TraitBoundModifier::None)
                && !names_self(bound.to_token_stream()) =>
        {
            Some(bound.clone())
        }
        _ => None,
    }
}

/// Where the trait's supertraits name `Self` other than through a `Self::`
/// path, and whether its parameters and `where` clause name it at all.
fn bounds(item: &syn::ItemTrait) -> SelfUse {
    let mut finder = SelfFinder::new();
    item.supertraits
        .iter()
        .for_each(|bound| finder.visit_type_param_bound(bound));
    if generics_name_self(&item.generics) {
        SelfUse::Elsewhere
    } else {
        finder.0
    }
}

/// The item as the domain sees it, at its position among every item of the
/// trait; tokens syn cannot read as an item are left out, for rustc to
/// report in the trait itself.
fn placed_item((position, item): (usize, &syn::TraitItem)) -> Option<Result<Placed, DomainErrors>> {
    let declaration = match item {
        syn::TraitItem::Fn(method) => method_declaration(method),
        syn::TraitItem::Type(associated) => type_declaration(associated),
        syn::TraitItem::Const(constant) => ConstantName::new(constant.ident.unraw().to_string())
            .map(ItemDeclaration::AssociatedConst),
        syn::TraitItem::Macro(call) => macro_name(&call.mac).map(ItemDeclaration::Macro),
        _ => return None,
    };
    Some(
        declaration
            .map(|declaration| place(position, declaration))
            .map_err(DomainErrors::from),
    )
}

fn place(position: usize, declaration: ItemDeclaration) -> Placed {
    PlacedItem::new(ItemPosition::new(position), declaration)
}

fn method_declaration(method: &syn::TraitItemFn) -> Result<ItemDeclaration, DomainError> {
    let name = MethodName::new(method.sig.ident.unraw().to_string())?;
    Ok(ItemDeclaration::Method {
        name,
        syntax: method.clone(),
        shape: method_shape(&method.sig),
    })
}

fn type_declaration(associated: &syn::TraitItemType) -> Result<ItemDeclaration, DomainError> {
    let name = TypeName::new(associated.ident.unraw().to_string())?;
    Ok(ItemDeclaration::AssociatedType {
        name,
        syntax: associated.clone(),
        shape: associated_type_shape(associated),
    })
}

/// The last segment of the macro's path, as its call is written.
fn macro_name(call: &syn::Macro) -> Result<MacroName, DomainError> {
    let last = call
        .path
        .segments
        .last()
        .map(|segment| segment.ident.unraw().to_string());
    MacroName::new(last.unwrap_or_default())
}
