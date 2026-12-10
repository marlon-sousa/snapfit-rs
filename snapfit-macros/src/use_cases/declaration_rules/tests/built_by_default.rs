//! Tests: a field that `Default::default()` would build though it is async
//! or fallible is not the declaration rules' to refuse.

use rstest::rstest;

use super::super::*;
use crate::domain::{Execution, Fallibility, FieldSetting};
use crate::test_support::{container, dependency};

#[rstest]
#[case::written(Execution::Async.into(), Fallibility::Fallible.into())]
#[case::defaulted(
    FieldSetting::Defaulted(Execution::Async),
    FieldSetting::Defaulted(Fallibility::Fallible)
)]
fn a_field_built_by_default_that_is_async_or_fallible_is_left_to_the_field_defaults(
    #[case] execution: FieldSetting<Execution>,
    #[case] fallibility: FieldSetting<Fallibility>,
) {
    let mut rates = dependency("rates", &[]);
    rates.construction = Some(Construction::Constructor(Constructor::Default));
    rates.execution = execution;
    rates.fallibility = fallibility;

    assert!(rule_violations(&container(vec![rates])).is_empty());
}
