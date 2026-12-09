//! Service: the plan of a container so far, which each step of planning adds
//! a part to. Plays the role of its parent.

use crate::domain::{
    Concurrency, ConstructionPlan, ContainerDeclaration, DispatchedTypePlan, Execution, Fallibility,
};
use crate::use_cases::concurrency::shared_singletons;
use crate::use_cases::execution::container_execution;
use crate::use_cases::fallibility::container_fallibility;
use crate::use_cases::resolver::ResolvedSteps;
use crate::use_cases::static_dispatch::dispatched_types;

/// The plan's parts: the steps, which start with none resolved and are set
/// by a step of planning, and what no problem can stop.
pub(super) struct PlanBuilder<'a, C, F, S, T> {
    pub(super) steps: ResolvedSteps<&'a C, &'a F>,
    execution: Execution,
    pub(super) concurrency: Concurrency,
    fallibility: Fallibility,
    dispatched_types: Vec<DispatchedTypePlan<S, T>>,
}

impl<'a, C, F, S: Clone, T: Clone> PlanBuilder<'a, C, F, S, T> {
    /// The parts of the plan that no problem can stop.
    pub(super) fn new(container: &'a ContainerDeclaration<C, F, S, T>) -> Self {
        Self {
            steps: ResolvedSteps::none(&container.syntax),
            execution: container_execution(container),
            concurrency: Concurrency::default(),
            fallibility: container_fallibility(container),
            dispatched_types: dispatched_types(container),
        }
    }
}

impl<'a, C, F, S, T> PlanBuilder<'a, C, F, S, T> {
    pub(super) fn build(self) -> ConstructionPlan<&'a C, &'a F, S, T> {
        let mut plan =
            self.steps
                .into_plan(self.execution, self.fallibility, self.dispatched_types);
        plan.concurrency = self.concurrency;
        plan.shared = shared_singletons(&plan.construction_order);
        plan
    }
}
