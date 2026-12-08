//! Service: plans a container, reporting every problem its declaration has at once.

use crate::domain::{ConstructionPlan, ContainerDeclaration, DomainErrors, FeatureGate};
use crate::use_cases::context_rules::context_violations;
use crate::use_cases::declaration_rules::rule_violations;
use crate::use_cases::error_rules::error_violations;
use crate::use_cases::execution::container_execution;
use crate::use_cases::fallibility::container_fallibility;
use crate::use_cases::provider_names::provider_getter_clashes;
use crate::use_cases::resolver::resolve;
use crate::use_cases::static_dispatch::{dispatch_violations, dispatched_types};

#[cfg(test)]
mod tests;

pub(crate) fn plan_container<C, F, S: Clone, T: Clone + PartialEq>(
    container: ContainerDeclaration<C, F, S, T>,
    gate: FeatureGate,
) -> Result<ConstructionPlan<C, F, S, T>, DomainErrors> {
    let mut refusals = gate.refusals(&container);
    refusals.extend(rule_violations(&container));
    refusals.extend(context_violations(&container));
    refusals.extend(error_violations(&container));
    refusals.extend(dispatch_violations(&container));
    refusals.extend(provider_getter_clashes(&container));
    let types = dispatched_types(&container);
    let checked = DomainErrors::check(refusals);
    let execution = container_execution(&container);
    let fallibility = container_fallibility(&container);
    let steps = resolve(container);
    let ((_, execution), steps) =
        DomainErrors::both(DomainErrors::both(checked, execution), steps)?;
    Ok(steps.into_plan(execution, fallibility, types))
}
