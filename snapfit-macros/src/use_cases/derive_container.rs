//! Service: plans a container, reporting every problem its declaration has at once.

use crate::domain::{ConstructionPlan, ContainerDeclaration, DomainErrors, Pipeline};
use crate::use_cases::concurrency::container_concurrency;
use crate::use_cases::context_rules::context_violations;
use crate::use_cases::declaration_rules::rule_violations;
use crate::use_cases::error_rules::error_violations;
use crate::use_cases::feature_gate::planned_refusals;
use crate::use_cases::field_defaults::{default_violations, follow_field_defaults};
use crate::use_cases::provider_names::provider_getter_clashes;
use crate::use_cases::resolver::resolve;
use crate::use_cases::static_dispatch::dispatch_violations;

mod plan_builder;
#[cfg(test)]
mod tests;

use plan_builder::PlanBuilder;

/// The plan of `container`, which borrows its syntax, or every problem it
/// has, once each field follows the container's `field_defaults`.
pub(crate) fn plan_container<C, F, S: Clone, T: Clone + PartialEq>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Result<ConstructionPlan<&C, &F, S, T>, DomainErrors> {
    let followed = follow_field_defaults(container);
    Pipeline::new()
        .step(check_rules)
        .step(decide_concurrency)
        .step(resolve_steps)
        .process(&followed, PlanBuilder::new(&followed))
        .map(PlanBuilder::build)
}

/// Every planned feature used, and every refusal of the rules a container must keep.
fn check_rules<C, F, S, T: Clone + PartialEq>(
    container: &ContainerDeclaration<C, F, S, T>,
    _: &mut PlanBuilder<C, F, S, T>,
) -> Result<(), DomainErrors> {
    let mut refusals = planned_refusals(container);
    refusals.extend(default_violations(container));
    refusals.extend(rule_violations(container));
    refusals.extend(context_violations(container));
    refusals.extend(error_violations(container));
    refusals.extend(dispatch_violations(container));
    refusals.extend(provider_getter_clashes(container));
    DomainErrors::check(refusals)
}

fn decide_concurrency<C, F, S, T>(
    container: &ContainerDeclaration<C, F, S, T>,
    plan: &mut PlanBuilder<C, F, S, T>,
) -> Result<(), DomainErrors> {
    plan.concurrency = container_concurrency(container)?;
    Ok(())
}

fn resolve_steps<C: Clone, F: Clone, S: Clone, T: Clone + PartialEq>(
    container: &ContainerDeclaration<C, F, S, T>,
    plan: &mut PlanBuilder<C, F, S, T>,
) -> Result<(), DomainErrors> {
    plan.steps = resolve(container)?;
    Ok(())
}
