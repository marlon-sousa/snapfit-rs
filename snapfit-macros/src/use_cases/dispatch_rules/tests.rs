use super::*;
use crate::test_support::dispatched_trait;

#[test]
fn a_safe_trait_is_not_refused() {
    assert_eq!(safety_refusal(&dispatched_trait(Vec::new())), None);
}

#[test]
fn an_unsafe_trait_is_refused() {
    let mut declaration = dispatched_trait(Vec::new());
    declaration.safety = Safety::Unsafe;

    assert_eq!(
        safety_refusal(&declaration),
        Some(DomainError::DispatchedTrait(DispatchProblem::UnsafeTrait(
            declaration.name.clone()
        )))
    );
}

#[test]
fn a_trait_whose_bounds_name_self_is_refused() {
    let mut declaration = dispatched_trait(Vec::new());
    assert_eq!(bounds_refusal(&declaration), None);
    declaration.bounds = SelfUse::Elsewhere;

    assert_eq!(
        bounds_refusal(&declaration),
        Some(DomainError::DispatchedTrait(
            DispatchProblem::SelfInTraitBounds(declaration.name.clone())
        ))
    );
}
