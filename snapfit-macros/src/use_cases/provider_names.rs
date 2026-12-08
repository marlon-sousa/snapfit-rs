//! Policy: whether a field's getter takes the name of a transient's
//! `get_<field>_provider`, which every transient has.

use crate::domain::{ContainerDeclaration, DeclarationProblem, DependencyDeclaration, DomainError};

mod getter_form;
#[cfg(test)]
mod tests;

use getter_form::GetterForms;

/// One error for each field whose `get_<field>` getter is a transient's
/// `get_<transient>_provider`; the getter of a transient that can fail is
/// `try_get_<field>`, which clashes with no provider's.
pub(crate) fn provider_getter_clashes<C, F, S, T: PartialEq>(
    container: &ContainerDeclaration<C, F, S, T>,
) -> Vec<DomainError> {
    let transients: Vec<_> = container.dependencies.iter().filter(is_transient).collect();
    let forms = GetterForms::new(&container.dependencies);
    container
        .dependencies
        .iter()
        .filter(|dependency| forms.has_get_getter(dependency))
        .flat_map(|dependency| clashes_of(dependency, &transients))
        .collect()
}

fn clashes_of<F, T>(
    dependency: &DependencyDeclaration<F, T>,
    transients: &[&DependencyDeclaration<F, T>],
) -> Vec<DomainError> {
    let getter = dependency.name.without_raw_prefix();
    transients
        .iter()
        .filter(|transient| getter == provider_getter_stem(transient))
        .map(|transient| clash(dependency, transient))
        .collect()
}

fn clash<F, T>(
    dependency: &DependencyDeclaration<F, T>,
    transient: &&DependencyDeclaration<F, T>,
) -> DomainError {
    DeclarationProblem::ProviderGetterTaken {
        dependency: dependency.name.clone(),
        transient: transient.name.clone(),
    }
    .into()
}

/// `cart_provider` for the transient `cart`, whose provider's getter is `get_cart_provider`.
fn provider_getter_stem<F, T>(transient: &&DependencyDeclaration<F, T>) -> String {
    format!("{}_provider", transient.name.without_raw_prefix())
}

fn is_transient<F, T>(dependency: &&DependencyDeclaration<F, T>) -> bool {
    dependency.lifecycle.is_transient()
}
