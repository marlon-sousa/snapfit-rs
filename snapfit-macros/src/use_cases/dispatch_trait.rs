//! Service: plans the impls of a dispatched trait, reporting every problem
//! of the attribute and of the trait at once.

use crate::domain::{
    Annotated, DispatchAttribute, DispatchPlan, DispatchProblem, DomainErrors, TraitDeclaration,
};
use crate::use_cases::dispatch_rules::{arguments_refusal, bounds_refusal, safety_refusal};
use crate::use_cases::forwarding::forwarding;

#[cfg(test)]
mod tests;

/// The plan of the trait `attribute` marks, which borrows its syntax, or
/// every problem the attribute and the trait have.
pub(crate) fn plan_dispatch<T, M, A>(
    attribute: &DispatchAttribute<T, M, A>,
) -> Result<DispatchPlan<&T, &M, &A>, DomainErrors> {
    let arguments = arguments_refusal(attribute.arguments);
    match &attribute.annotated {
        Annotated::Trait(declaration) => {
            let header = DomainErrors::check(
                arguments
                    .into_iter()
                    .chain(safety_refusal(declaration))
                    .chain(bounds_refusal(declaration))
                    .collect(),
            );
            DomainErrors::join(header, plan_items(declaration), |(), plan| plan)
        }
        // The trait's own problems are the last mark's to report, once.
        Annotated::MarkedAgain(name) => Err(DomainErrors::new(
            DispatchProblem::MarkedAgain(name.clone()).into(),
            arguments.into_iter().collect(),
        )),
        Annotated::Other => Err(DomainErrors::new(
            DispatchProblem::NotATrait.into(),
            arguments.into_iter().collect(),
        )),
    }
}

fn plan_items<T, M, A>(
    declaration: &TraitDeclaration<T, M, A>,
) -> Result<DispatchPlan<&T, &M, &A>, DomainErrors> {
    let items = DomainErrors::collect(
        declaration
            .items
            .iter()
            .map(|item| forwarding(&declaration.name, item)),
    )?;
    Ok(DispatchPlan::new(&declaration.syntax, items))
}
