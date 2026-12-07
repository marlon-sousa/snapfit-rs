//! Policy: how the getter of a value that can fail reports its failure,
//! typed when every fallible field of its chain names its error.

use std::collections::HashSet;
use std::rc::Rc;

use super::step::is_fallible_fresh_value;
use crate::domain::{
    DomainError, ErrorReport, Fallibility, Link, Step, TypedErrorProblem, VariantNaming,
};

/// Typed when every fallible field of the value's chain names its error:
/// the step itself, and the chain of each fallible fresh value it receives.
pub(super) fn error_report<F, T>(
    own: Fallibility,
    own_error: Option<&T>,
    links: &[Link<F>],
) -> ErrorReport<F> {
    if own.is_fallible() && own_error.is_none() {
        return ErrorReport::Boxed;
    }
    let chains: Option<Vec<Vec<Rc<Step<F>>>>> = links
        .iter()
        .filter(|link| is_fallible_fresh_value(link))
        .map(typed_chain)
        .collect();
    chains.map_or(ErrorReport::Boxed, typed_report)
}

fn typed_report<F>(chains: Vec<Vec<Rc<Step<F>>>>) -> ErrorReport<F> {
    ErrorReport::Typed(each_once(chains.into_iter().flatten()))
}

/// The fallible steps a fresh value's getter would report, itself last
/// when it can fail itself, or none when its report is boxed.
fn typed_chain<F>(link: &Link<F>) -> Option<Vec<Rc<Step<F>>>> {
    let ErrorReport::Typed(received) = &link.step.error_report else {
        return None;
    };
    let own = link
        .step
        .fallibility
        .is_fallible()
        .then(|| Rc::clone(&link.step));
    Some(received.iter().cloned().chain(own).collect())
}

/// The steps in the order given, each kept where it first appears.
fn each_once<F>(steps: impl Iterator<Item = Rc<Step<F>>>) -> Vec<Rc<Step<F>>> {
    let mut seen = HashSet::new();
    steps.filter(|step| seen.insert(Rc::as_ptr(step))).collect()
}

/// A fallible field whose report is typed is a variant of its own getter's
/// enum, and of every enum whose chain holds it, which its name must give.
pub(super) fn unnamed_variant<F>(step: &Step<F>, naming: VariantNaming) -> Option<DomainError> {
    (step.error_report.is_typed()
        && step.fallibility.is_fallible()
        && naming.is_not_an_identifier())
    .then(|| {
        TypedErrorProblem::NoVariantName {
            dependency: step.name.clone(),
        }
        .into()
    })
}
