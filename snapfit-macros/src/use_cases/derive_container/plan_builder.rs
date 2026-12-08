//! Service: the plan of a container so far, which each step of planning adds
//! a part to. Plays the role of its parent.

use derive_new::new;

use crate::domain::{
    ConstructionPlan, ContainerDeclaration, DispatchedTypePlan, Execution, Fallibility, FeatureGate,
};
use crate::use_cases::fallibility::container_fallibility;
use crate::use_cases::resolver::ResolvedSteps;
use crate::use_cases::static_dispatch::dispatched_types;

/// The container to plan, and what this build of snapfit accepts.
#[derive(new)]
pub(super) struct Planning<'a, C, F, S, T> {
    pub(super) container: &'a ContainerDeclaration<C, F, S, T>,
    pub(super) gate: FeatureGate,
}

/// The plan's parts: the steps, which start with none resolved, and how the
/// container is executed, each set by a step of planning.
pub(super) struct PlanBuilder<'a, C, F, S, T> {
    pub(super) steps: ResolvedSteps<&'a C, &'a F>,
    pub(super) execution: Execution,
    fallibility: Fallibility,
    dispatched_types: Vec<DispatchedTypePlan<S, T>>,
}

impl<'a, C, F, S: Clone, T: Clone> PlanBuilder<'a, C, F, S, T> {
    /// The parts of the plan that no problem can stop.
    pub(super) fn new(container: &'a ContainerDeclaration<C, F, S, T>) -> Self {
        Self {
            steps: ResolvedSteps::none(&container.syntax),
            execution: Execution::default(),
            fallibility: container_fallibility(container),
            dispatched_types: dispatched_types(container),
        }
    }
}

impl<'a, C, F, S, T> PlanBuilder<'a, C, F, S, T> {
    pub(super) fn build(self) -> ConstructionPlan<&'a C, &'a F, S, T> {
        self.steps
            .into_plan(self.execution, self.fallibility, self.dispatched_types)
    }
}
