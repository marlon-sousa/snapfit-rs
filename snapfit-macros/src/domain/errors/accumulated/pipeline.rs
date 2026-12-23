//! Error: runs steps that each add their part to a model, keeping every
//! error of every step. Plays the role of its parent.

use derive_new::new;

use super::DomainErrors;

#[cfg(test)]
mod tests;

/// One step of a pipeline: adds its part of `input` to the model, or says
/// what is wrong with it.
pub(crate) type PipelineStep<Input, Model> = fn(&Input, &mut Model) -> Result<(), DomainErrors>;

/// Steps that each add their part to a model, in the order given. Every step
/// runs, so that no problem hides another.
#[derive(new)]
pub(crate) struct Pipeline<Input: ?Sized, Model> {
    #[new(default)]
    steps: Vec<PipelineStep<Input, Model>>,
}

impl<Input: ?Sized, Model> Pipeline<Input, Model> {
    /// The pipeline with `step` run after the others.
    pub(crate) fn step(mut self, step: PipelineStep<Input, Model>) -> Self {
        self.steps.push(step);
        self
    }

    /// `model` with every step's part, or every error of every step, in the
    /// order of the steps.
    pub(crate) fn process(&self, input: &Input, mut model: Model) -> Result<Model, DomainErrors> {
        self.run(input, &mut model)?;
        Ok(model)
    }

    /// Every step run on `model`, which keeps each step's part even when
    /// another fails, or every error of every step, in the order of the steps.
    pub(crate) fn run(&self, input: &Input, model: &mut Model) -> Result<(), DomainErrors> {
        DomainErrors::collect(self.steps.iter().map(|step| step(input, model)))?;
        Ok(())
    }
}
