//! Policy: the step that builds a declared dependency, which the resolver
//! places, whether building one of its values can fail, and how its getter
//! reports that failure.

use super::delivery::links_of;
use super::walk::Resolved;
use std::rc::Rc;

use crate::domain::{
    Call, Delivery, DependencyDeclaration, Dispatch, DomainError, ErrorReport, Fallibility, Link,
    Step, TypedErrorProblem, VariantNaming,
};

/// The step that builds `declaration` by `call`, from the steps of its prerequisites.
pub(super) fn step_of<F, T: PartialEq>(
    declaration: DependencyDeclaration<F, T>,
    call: Call,
    dispatch: Dispatch,
    prerequisites: Vec<Resolved<F, T>>,
) -> Step<F> {
    let links = links_of(&declaration, &call, prerequisites);
    let DependencyDeclaration {
        name,
        syntax,
        lifecycle,
        execution,
        fallibility,
        context,
        error,
        ..
    } = declaration;
    let mut step = Step::new(name, syntax, lifecycle, execution, fallibility, call, links);
    step.dispatch = dispatch;
    step.context = context.map(|context| context.borrowing);
    step.value_fallibility = value_fallibility(fallibility, &step.prerequisites);
    if step.value_fallibility.is_fallible() {
        step.error_report = error_report(fallibility, error.as_ref(), &step.prerequisites);
    }
    step
}

/// Typed when every fallible field of the value's chain names its error:
/// the step itself, and the chain of each fallible fresh value it receives.
fn error_report<F, T>(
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
    steps.fold(Vec::new(), |mut kept, step| {
        if !kept.iter().any(|seen| Rc::ptr_eq(seen, &step)) {
            kept.push(step);
        }
        kept
    })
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

/// A value can fail when its own build can, or when a fresh value of a
/// transient it receives can.
fn value_fallibility<F>(own: Fallibility, links: &[Link<F>]) -> Fallibility {
    if own.is_fallible() || links.iter().any(is_fallible_fresh_value) {
        Fallibility::Fallible
    } else {
        Fallibility::Infallible
    }
}

fn is_fallible_fresh_value<F>(link: &Link<F>) -> bool {
    let fresh = match link.delivery {
        Delivery::Value => link.step.lifecycle.is_transient(),
        Delivery::WithContext(_) => true,
        Delivery::Provider => false,
    };
    fresh && link.step.value_fallibility.is_fallible()
}
