use rstest::rstest;

use super::*;
use crate::test_support::variant;

#[rstest]
#[case::its_own_when_the_field_builds_itself(
    Implementation::OfField,
    TypeSpelling::ThroughMacro,
    TypeSpelling::ThroughMacro
)]
#[case::its_own_when_it_lists_its_implementations(
    Implementation::Listed(vec![variant("Local")]),
    TypeSpelling::Written,
    TypeSpelling::Written
)]
#[case::the_implementation_s_when_it_names_one(
    Implementation::Named { variant: variant("Remote"), spelling: TypeSpelling::ThroughMacro },
    TypeSpelling::Written,
    TypeSpelling::ThroughMacro
)]
fn a_field_s_built_type_is_spelled_as_its_named_implementation_or_else_as_its_own_type(
    #[case] implementation: Implementation<&'static str>,
    #[case] own: TypeSpelling,
    #[case] expected: TypeSpelling,
) {
    assert_eq!(implementation.built_spelling(own), expected);
}
