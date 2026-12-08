//! Service: plans a container, reporting every problem its declaration has at once.

use crate::domain::{ConstructionPlan, ContainerDeclaration, DomainErrors, FeatureGate, Pipeline};
use crate::use_cases::context_rules::context_violations;
use crate::use_cases::declaration_rules::rule_violations;
use crate::use_cases::error_rules::error_violations;
use crate::use_cases::execution::container_execution;
use crate::use_cases::provider_names::provider_getter_clashes;
use crate::use_cases::resolver::resolve;
use crate::use_cases::static_dispatch::dispatch_violations;

mod plan_builder;
#[cfg(test)]
mod tests;

use plan_builder::{PlanBuilder, Planning};

/// The plan of `container`, which borrows its syntax, or every problem it has.
pub(crate) fn plan_container<C, F, S: Clone, T: Clone + PartialEq>(
    container: &ContainerDeclaration<C, F, S, T>,
    gate: FeatureGate,
) -> Result<ConstructionPlan<&C, &F, S, T>, DomainErrors> {
    Pipeline::new()
        .step(check_rules)
        .step(decide_execution)
        .step(resolve_steps)
        .process(&Planning::new(container, gate), PlanBuilder::new(container))
        .map(PlanBuilder::build)
}

/// Every refusal of the gate and of the rules a container must keep.
fn check_rules<C, F, S, T: Clone + PartialEq>(
    planning: &Planning<'_, C, F, S, T>,
    _: &mut PlanBuilder<'_, C, F, S, T>,
) -> Result<(), DomainErrors> {
    let container = planning.container;
    let mut refusals = planning.gate.refusals(container);
    refusals.extend(rule_violations(container));
    refusals.extend(context_violations(container));
    refusals.extend(error_violations(container));
    refusals.extend(dispatch_violations(container));
    refusals.extend(provider_getter_clashes(container));
    DomainErrors::check(refusals)
}

fn decide_execution<C, F, S, T>(
    planning: &Planning<'_, C, F, S, T>,
    plan: &mut PlanBuilder<'_, C, F, S, T>,
) -> Result<(), DomainErrors> {
    plan.execution = container_execution(planning.container)?;
    Ok(())
}

fn resolve_steps<'a, C, F, S: Clone, T: Clone + PartialEq>(
    planning: &Planning<'a, C, F, S, T>,
    plan: &mut PlanBuilder<'a, C, F, S, T>,
) -> Result<(), DomainErrors> {
    plan.steps = resolve(planning.container)?;
    Ok(())
}
