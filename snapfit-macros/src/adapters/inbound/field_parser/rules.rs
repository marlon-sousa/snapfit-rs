//! Adapter: the field attributes that cannot be turned into a declaration.

use crate::adapters::syntax::{ConditionalAttribute, attribute_word};
use crate::domain::{
    ArgumentProblem, AttributeProblem, DeclarationProblem, DependencyName, DomainError,
};

pub(super) fn ensure_unconditional(
    field: &syn::Field,
    name: &DependencyName,
) -> Result<(), DomainError> {
    let is_conditional = field.attrs.iter().any(is_cfg_or_cfg_attr);
    (!is_conditional)
        .then_some(())
        .ok_or_else(|| conditional_field(name))
}

fn is_cfg_or_cfg_attr(attr: &syn::Attribute) -> bool {
    attribute_word::<ConditionalAttribute>(attr).is_some()
}

fn conditional_field(name: &DependencyName) -> DomainError {
    DeclarationProblem::ConditionalField {
        dependency: name.clone(),
    }
    .into()
}

/// A problem with one of the field's attributes, saying which field.
pub(super) fn attribute_error(name: &DependencyName, problem: ArgumentProblem) -> DomainError {
    AttributeProblem::Field {
        dependency: name.clone(),
        problem,
    }
    .into()
}
