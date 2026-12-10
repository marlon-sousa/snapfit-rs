use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::{SelfBound, SelfUse};

#[test]
fn a_plain_associated_type_is_forwardable_in_every_way() {
    let associated: syn::TraitItemType = parse_quote!(
        type Row: Clone;
    );

    assert_eq!(
        associated_type_shape(&associated),
        AssociatedTypeShape::new(
            TypeParameters::None,
            SelfUse::Forwardable,
            SelfBound::Sized,
            Presence::Always
        )
    );
}

#[rstest]
#[case::generic_parameters(
    parse_quote!(type Rows<'a>;),
    AssociatedTypeShape::new(
        TypeParameters::Declared,
        SelfUse::Forwardable,
        SelfBound::Sized,
        Presence::Always,
    )
)]
#[case::self_in_a_bound(
    parse_quote!(type Twin: Into<Self>;),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Elsewhere,
        SelfBound::Sized,
        Presence::Always,
    )
)]
#[case::under_cfg(
    parse_quote!(
        #[cfg(test)]
        type Row;
    ),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Forwardable,
        SelfBound::Sized,
        Presence::Conditional,
    )
)]
#[case::under_cfg_attr_writing_cfg(
    parse_quote!(
        #[cfg_attr(test, cfg(test))]
        type Row;
    ),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Forwardable,
        SelfBound::Sized,
        Presence::Conditional,
    )
)]
#[case::where_trait_bound(
    parse_quote!(
        type Row
        where
            Self: Clone;
    ),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Forwardable,
        SelfBound::Trait,
        Presence::Always,
    )
)]
#[case::where_raw_sized_bound(
    parse_quote!(
        type Row
        where
            Self: r#Sized;
    ),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Forwardable,
        SelfBound::Sized,
        Presence::Always,
    )
)]
#[case::where_lifetime_bound(
    parse_quote!(
        type Row
        where
            Self: 'static;
    ),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Forwardable,
        SelfBound::Lifetime,
        Presence::Always,
    )
)]
#[case::cfg_attr_writing_no_cfg(
    parse_quote!(
        #[cfg_attr(docsrs, doc = "Rows of the table.")]
        type Row
        where
            Self: Sized;
    ),
    AssociatedTypeShape::new(
        TypeParameters::None,
        SelfUse::Forwardable,
        SelfBound::Sized,
        Presence::Always,
    )
)]
fn parameters_self_in_a_bound_and_a_cfg_are_each_read(
    #[case] associated: syn::TraitItemType,
    #[case] shape: AssociatedTypeShape,
) {
    assert_eq!(associated_type_shape(&associated), shape);
}
