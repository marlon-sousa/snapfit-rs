use super::*;
use crate::domain::DeclarationProblem;

#[test]
fn placing_a_placed_problem_again_moves_it_instead_of_nesting_it() {
    let problem = DomainError::from(DeclarationProblem::TupleStruct);
    let placed = problem
        .clone()
        .at_setting(SettingPlace::Container(SettingPosition::new(0)))
        .at_setting(SettingPlace::Field(SettingPosition::new(2)));
    assert_eq!(
        placed,
        DomainError::Placed(PlacedProblem {
            place: SettingPlace::Field(SettingPosition::new(2)),
            problem: Box::new(problem)
        })
    );
}
