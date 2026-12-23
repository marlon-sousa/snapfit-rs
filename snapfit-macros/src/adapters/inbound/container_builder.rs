//! Adapter: the container read so far, which each step of reading adds a
//! part to, and the declaration it builds. Plays the role of its parent.

use derive_new::new;

use super::container_settings::ContainerSettings;
use super::dispatch_declarations::DispatchDeclarations;
use crate::adapters::syntax::{ContainerSyntax, Declaration, FieldDeclaration, is_user_attribute};
use crate::domain::{
    Accepted, ConcurrencySetting, ContainerDeclaration, ContainerName, DomainError, DomainErrors,
    PlannedPositions, SettingPosition, TypeParameters,
};

/// The container's struct, with the parts each step has read.
#[derive(new)]
pub(super) struct ContainerBuilder<'a> {
    item: &'a syn::ItemStruct,
    #[new(value = "ContainerSettings::new()")]
    pub(super) settings: ContainerSettings,
    /// Where `concurrent_build` is written, when it is and can be found.
    #[new(default)]
    pub(super) concurrency_position: Option<SettingPosition>,
    #[new(default)]
    pub(super) planned_positions: PlannedPositions,
    #[new(default)]
    pub(super) dispatch: DispatchDeclarations,
    #[new(default)]
    pub(super) dependencies: Vec<FieldDeclaration>,
    /// The problems found that leave the container readable, such as a
    /// setting written again.
    #[new(default)]
    pub(super) refused: Vec<DomainError>,
}

impl ContainerBuilder<'_> {
    /// The declaration, with the problems that leave it readable, or every
    /// problem found: the steps' or the declaration's, then those.
    pub(super) fn finish(
        mut self,
        read: Result<(), DomainErrors>,
    ) -> Result<Accepted<Declaration>, DomainErrors> {
        let refused = std::mem::take(&mut self.refused);
        Accepted::of(read.and_then(|()| self.build()), refused)
    }

    /// The declaration, or why the struct's name cannot name a container.
    fn build(self) -> Result<Declaration, DomainErrors> {
        let name = ContainerName::new(self.item.ident.to_string())?;
        let ContainerSettings {
            parent,
            introspection,
            field_defaults,
            concurrency,
            runtime,
            ..
        } = self.settings;
        let leaf_ident = field_defaults.leaf_ident;
        let mut container = ContainerDeclaration::new(name, syntax(self.item, leaf_ident, runtime));
        container.type_parameters = type_parameters(&self.item.generics);
        container.parent = parent;
        container.introspection = introspection;
        container.planned_positions = self.planned_positions;
        container.field_defaults = field_defaults.defaults;
        container.concurrency = ConcurrencySetting::new(concurrency, self.concurrency_position);
        container.dispatched_types = self.dispatch.declarations;
        container.extensions = self.dispatch.extensions;
        container.dependencies = self.dependencies;
        Ok(container)
    }
}

fn syntax(
    item: &syn::ItemStruct,
    leaf_constructor: Option<syn::Ident>,
    runtime: syn::Path,
) -> ContainerSyntax {
    ContainerSyntax {
        ident: item.ident.clone(),
        leaf_constructor,
        runtime,
        vis: item.vis.clone(),
        attrs: item
            .attrs
            .iter()
            .filter(is_user_attribute)
            .cloned()
            .collect(),
    }
}

fn type_parameters(generics: &syn::Generics) -> TypeParameters {
    if generics.params.is_empty() && generics.where_clause.is_none() {
        TypeParameters::None
    } else {
        TypeParameters::Declared
    }
}
