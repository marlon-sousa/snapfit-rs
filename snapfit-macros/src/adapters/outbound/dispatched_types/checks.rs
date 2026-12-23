//! Adapter: the checks that a dispatched type and each of its
//! implementations implement its trait, and that each other spelling of an
//! implementation names the same type. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;

use super::dispatches::dispatches;
use super::named_types;
use crate::adapters::outbound::container_self::path_naming_container;
use crate::adapters::outbound::deprecation::container_name;
use crate::adapters::outbound::spanned::spanned_runtime;
use crate::adapters::outbound::user_allows::attributes;
use crate::adapters::syntax::{ContainerSyntax, DispatchSyntax, DispatchedTypeSyntax, NamedType};
use crate::domain::Respelling;

/// The dispatched type implements the trait, which snapfit's words report
/// at the trait in `static_dispatch_for`, and so does each implementation,
/// which rustc reports at the type where a field or a list names it. Each
/// other spelling of an implementation must be the type it holds; when it
/// is not, snapfit's own message reports it there. In the checks' own
/// items `Self` would not name the container. The trait is bound in a `where`
/// clause, since rustc suggests a type parameter after a bound written inline.
pub(super) fn emit_checks(
    container: &ContainerSyntax,
    planned: &DispatchedTypeSyntax,
    runtime: &syn::Path,
) -> TokenStream {
    let syntax = DispatchSyntax {
        trait_path: path_naming_container(&planned.syntax.trait_path, &container_name(container)),
        name: planned.syntax.name.clone(),
    };
    let DispatchSyntax { trait_path, name } = &syntax;
    let dispatched = format_ident!("{}", name, span = trait_path.span());
    let implementations = named_types(planned).map(implements);
    let respellings = planned
        .respelled
        .iter()
        .map(|respelling| same_type(respelling, runtime));
    let repeated = planned.repeated.iter().filter_map(named_alone);
    let dispatches = dispatches(&container.ident, &syntax, &dispatched);
    quote! {
        const _: () = {
            #dispatches
            fn __snapfit_implements<__SnapfitDispatched: ?::core::marker::Sized>()
            where
                __SnapfitDispatched: #trait_path,
            {
            }
            #(#implementations)*
            #(#respellings)*
            #(#repeated)*
        };
    }
}

/// The check of one implementation, spanned at the type that names it.
fn implements(NamedType { ty, allows }: &NamedType) -> TokenStream {
    let allows = attributes(allows);
    quote_spanned!(ty.span()=> #allows let _ = __snapfit_implements::<#ty>;)
}

/// The other naming of an implementation, under its own field's allows alone,
/// when the field of the naming held allows something: the check of that one
/// may then be quiet about what this field does not allow. It names the type
/// alone, since a type that does not implement the trait is one mistake,
/// which the check of the naming held reports.
fn named_alone(Respelling { kept, written }: &Respelling<NamedType>) -> Option<TokenStream> {
    let NamedType { ty, allows } = written;
    let allows = attributes(allows);
    (!kept.allows.is_empty())
        .then(|| quote_spanned!(ty.span()=> #allows let _ = ::core::marker::PhantomData::<#ty>;))
}

/// The check of one other spelling, spanned at it, under the allows of both
/// fields, beside the other named alone.
fn same_type(respelling: &Respelling<NamedType>, runtime: &syn::Path) -> TokenStream {
    let alone = named_alone(respelling);
    let Respelling { kept, written } = respelling;
    let allows = attributes(written.allows.iter().chain(&kept.allows));
    let NamedType { ty: written, .. } = written;
    let NamedType { ty: kept, .. } = kept;
    let runtime = spanned_runtime(runtime, written.span());
    quote_spanned! {written.span()=>
        #alone
        #allows
        let _ = #runtime::__private::same_type::<#written, #kept>;
    }
}
