//! Adapter: the call that builds a value, from how its field is built, and
//! the type it builds. Plays the role of its parent.

use proc_macro2::TokenStream;

use super::builder::builder_call;
use super::constructor::constructor_call;
use super::factory::factory_call;
use super::{Argument, Site};
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Call, Step, Wrapping};

/// The call that builds a value, how the value is wrapped, and the type the
/// call should build, absent for a factory's call, which its trait types.
pub(super) struct Called<'a> {
    pub(super) call: TokenStream,
    pub(super) wrapping: Wrapping,
    pub(super) built_type: Option<&'a syn::Type>,
}

/// The call that builds `step`'s value from `args`.
pub(super) fn called<'a>(
    step: &Step<&'a FieldSyntax>,
    site: Site<'_>,
    args: impl Iterator<Item = Argument>,
) -> Called<'a> {
    let field = step.syntax;
    match &step.call {
        Call::Constructor {
            constructor,
            wrapping,
        } => {
            let built_type = target(field, *wrapping);
            Called {
                call: constructor_call(
                    built_type,
                    constructor,
                    field,
                    site,
                    args.map(Argument::in_call),
                ),
                wrapping: *wrapping,
                built_type: Some(built_type),
            }
        }
        Call::Builder { methods, wrapping } => {
            let built_type = target(field, *wrapping);
            Called {
                call: builder_call(built_type, methods, field, args.map(Argument::in_call)),
                wrapping: *wrapping,
                built_type: Some(built_type),
            }
        }
        Call::Factory => Called {
            call: factory_call(step, site, args),
            wrapping: Wrapping::None,
            built_type: None,
        },
    }
}

/// The type `step`'s call should build, absent for a factory's call, which
/// its trait types.
pub(in super::super) fn built_type<'a>(step: &Step<&'a FieldSyntax>) -> Option<&'a syn::Type> {
    match &step.call {
        Call::Constructor { wrapping, .. } | Call::Builder { wrapping, .. } => {
            Some(target(step.syntax, *wrapping))
        }
        Call::Factory => None,
    }
}

/// The type whose function builds the value: the type `implementation`
/// names, or `T` when the field holds `Arc<T>`. A variant is built only
/// from the implementation a field names.
fn target(field: &FieldSyntax, wrapping: Wrapping) -> &syn::Type {
    match (&field.implementation, wrapping) {
        (Some(implementation), _) => implementation,
        (None, Wrapping::Arc | Wrapping::ArcOfVariant) => &field.arc_inner,
        (None, Wrapping::None | Wrapping::Variant) => &field.ty,
    }
}
