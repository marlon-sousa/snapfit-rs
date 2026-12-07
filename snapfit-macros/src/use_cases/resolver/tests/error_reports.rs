use super::*;
use crate::domain::{ErrorReport, TypedErrorProblem, VariantNaming};

/// A transient listing `prerequisites`, fallible when `named` says so, and
/// then naming an error when `named` is `Some(true)`.
fn transient(
    text: &'static str,
    prerequisites: &[&str],
    named: Option<bool>,
) -> DependencyDeclaration<&'static str> {
    let mut declared = dependency(text, prerequisites);
    declared.lifecycle = Lifecycle::Transient;
    if let Some(named) = named {
        declared.fallibility = Fallibility::Fallible;
        declared.error = named.then_some(());
    }
    declared
}

/// The names of the variants each field's getter reports in its enum, or
/// `None` for a boxed report.
fn variants(dependencies: Vec<DependencyDeclaration<&'static str>>) -> Vec<Option<Vec<String>>> {
    let plan = plan(container(dependencies), Execution::Sync);
    plan.declaration_order
        .iter()
        .map(|step| match &step.error_report {
            ErrorReport::Boxed => None,
            ErrorReport::Typed(received) => Some(
                received
                    .iter()
                    .map(|variant| variant.name.as_str())
                    .chain(step.fallibility.is_fallible().then(|| step.name.as_str()))
                    .map(str::to_string)
                    .collect(),
            ),
        })
        .collect()
}

fn named(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(ToString::to_string).collect())
}

#[test]
fn a_chain_whose_every_fallible_field_names_its_error_is_typed_with_each_field_once_in_order() {
    let reports = variants(vec![
        transient("open", &[], Some(true)),
        transient("report", &["open"], None),
        transient("archive", &["open", "report"], Some(true)),
        transient("plain", &[], None),
    ]);

    assert_eq!(
        reports,
        [
            named(&["open"]),
            named(&["open"]),
            named(&["open", "archive"]),
            None
        ]
    );
}

#[test]
fn one_fallible_field_without_an_error_boxes_every_getter_whose_chain_holds_it() {
    let reports = variants(vec![
        transient("open", &[], Some(true)),
        transient("untyped", &[], Some(false)),
        transient("report", &["open", "untyped"], None),
        transient("summary", &["report"], Some(true)),
    ]);

    assert_eq!(reports, [named(&["open"]), None, None, None]);
}

#[test]
fn a_singleton_is_no_part_of_a_transient_s_chain() {
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible;
    let reports = variants(vec![config, transient("open", &["config"], Some(true))]);

    assert_eq!(reports, [None, named(&["open"])]);
}

#[test]
fn a_field_that_would_be_a_variant_needs_a_name_that_gives_one() {
    let unnamed = |named: Option<bool>| {
        let mut field = transient("self_", &[], named);
        field.variant_naming = VariantNaming::NotAnIdentifier;
        field
    };
    let refused = DomainError::from(TypedErrorProblem::NoVariantName {
        dependency: name("self_"),
    });

    assert_eq!(errors_of(vec![unnamed(Some(true))]), [refused]);
    assert!(resolve(container(vec![unnamed(Some(false))])).is_ok());
    assert!(resolve(container(vec![unnamed(None)])).is_ok());
}

#[test]
fn a_field_whose_own_chain_is_boxed_is_no_variant_and_keeps_its_name() {
    let mut first = transient("self_", &["untyped"], Some(true));
    first.variant_naming = VariantNaming::NotAnIdentifier;

    assert!(
        resolve(container(vec![
            transient("untyped", &[], Some(false)),
            first
        ]))
        .is_ok()
    );
}
