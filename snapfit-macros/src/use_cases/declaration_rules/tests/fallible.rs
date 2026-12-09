//! Tests: the rules a field that writes `fallible = true` breaks when what
//! would build it cannot fail.

use super::super::*;
use crate::domain::{DependencyName, Execution, Fallibility, FieldSetting};
use crate::test_support::{container, dependency};

fn built_by_default(name: &str) -> DependencyDeclaration<()> {
    let mut dependency = dependency(name, &[]);
    dependency.construction = Some(Construction::Constructor(Constructor::Default));
    dependency
}

#[test]
fn default_is_refused_on_a_field_that_writes_fallible_because_it_cannot_fail() {
    let mut rates = built_by_default("rates");
    rates.fallibility = Fallibility::Fallible.into();

    assert_eq!(
        rule_violations(&container(vec![rates])),
        [DomainError::Build(BuildProblem::CannotFail {
            dependency: DependencyName::new("rates").unwrap(),
        })]
    );
}

#[test]
fn a_field_made_async_or_fallible_by_the_container_s_defaults_is_left_to_the_field_defaults() {
    let mut rates = built_by_default("rates");
    rates.fallibility = FieldSetting::Defaulted(Fallibility::Fallible);
    rates.execution = FieldSetting::Defaulted(Execution::Async);

    assert!(rule_violations(&container(vec![rates])).is_empty());
}
