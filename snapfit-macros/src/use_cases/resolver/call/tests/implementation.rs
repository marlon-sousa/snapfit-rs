use rstest::rstest;

use super::*;
use crate::domain::TypeSpelling;

fn named(shape: TypeShape, construction: Option<Construction>) -> DependencyDeclaration<()> {
    let mut dependency = dependency(shape, construction);
    dependency.implementation = Implementation::Named {
        variant: variant("Stripe"),
        spelling: TypeSpelling::Written,
    };
    dependency
}

#[test]
fn an_arc_of_a_trait_object_is_built_by_the_named_implementation_and_wrapped() {
    let call = undispatched(&named(TypeShape::ArcTraitObject, None), &Constructor::New);

    assert_eq!(call, Ok(constructor(Wrapping::Arc)));
}

#[test]
fn an_arc_of_a_trait_object_without_an_implementation_or_factory_is_refused() {
    let call = undispatched(
        &dependency(TypeShape::ArcTraitObject, None),
        &Constructor::New,
    );

    assert_eq!(
        call,
        Err(refusal(TraitObjectProblem::WithoutImplementation))
    );
}

#[rstest]
#[case::value(
    TypeShape::Value,
    None,
    TraitObjectProblem::ImplementationWithoutTraitObject
)]
#[case::arc(
    TypeShape::Arc,
    None,
    TraitObjectProblem::ImplementationWithoutTraitObject
)]
#[case::trait_object(
    TypeShape::TraitObject,
    None,
    TraitObjectProblem::ImplementationOutsideArc
)]
#[case::keeps_a_trait_object(
    TypeShape::KeepsTraitObject,
    None,
    TraitObjectProblem::ImplementationKeptInside
)]
#[case::arc_keeps_a_trait_object(
    TypeShape::ArcKeepsTraitObject,
    None,
    TraitObjectProblem::ImplementationKeptInside
)]
#[case::factory(
    TypeShape::ArcTraitObject,
    Some(Construction::Factory),
    TraitObjectProblem::ImplementationWithFactory
)]
fn an_implementation_is_refused_where_it_cannot_be_built(
    #[case] shape: TypeShape,
    #[case] construction: Option<Construction>,
    #[case] problem: TraitObjectProblem,
) {
    let call = undispatched(&named(shape, construction), &Constructor::New);
    assert_eq!(call, Err(refusal(problem)));
}

#[rstest]
fn a_list_of_implementations_is_refused_on_every_field_that_holds_no_dispatched_type(
    #[values(
        TypeShape::Value,
        TypeShape::Arc,
        TypeShape::ArcTraitObject,
        TypeShape::TraitObject,
        TypeShape::KeepsTraitObject,
        TypeShape::ArcKeepsTraitObject
    )]
    shape: TypeShape,
    #[values(None, Some(Construction::Factory))] construction: Option<Construction>,
) {
    let mut listing = dependency(shape, construction);
    listing.implementation = Implementation::Listed(vec![variant("Stripe")]);
    let call = undispatched(&listing, &Constructor::New);
    assert_eq!(call, Err(refusal(TraitObjectProblem::ImplementationList)));
}
