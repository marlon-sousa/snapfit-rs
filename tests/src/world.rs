use compile_outcomes::Outcome;
use cucumber::World;

use crate::async_world::AsyncContainers;
use crate::build_world::BuildContainers;
use crate::codegen_containers::unit_struct_named_field::UnitStructNamedFieldContainer;
use crate::codegen_containers::{
    DerivedAfterContainer, DerivedBeforeContainer, DerivedContainer, TypedFieldsContainer,
};
use crate::containers::{AppContainer, checkout, multi_db, ordered};
use crate::layered_containers::LayeredShopContainer;
use crate::stale_library::StaleLibrary;

mod fixtures;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioBlueprint {
    SharedSingletons,
    MultiDatabase,
    TypedFields,
    DerivesBeforeAttribute,
    DerivesAfterAttribute,
    UnitStructNamedField,
    LayeredShop,
}

#[derive(Default, World)]
pub struct ContainerWorld {
    blueprint: Option<ScenarioBlueprint>,
    app_container: Option<AppContainer>,
    multi_db_container: Option<multi_db::AppContainer>,
    typed_fields_container: Option<TypedFieldsContainer>,
    derived_container: Option<Box<dyn DerivedContainer>>,
    unit_struct_named_field: Option<UnitStructNamedFieldContainer>,
    selected_fixture: Option<String>,
    compile_outcome: Option<&'static Outcome>,
    stale_library: Option<StaleLibrary>,
    construction_order: Vec<&'static str>,
    checkout_container: Option<checkout::CheckoutContainer>,
    layered_shop: Option<LayeredShopContainer>,
    pub built: BuildContainers,
    pub asynchronous: AsyncContainers,
}

impl ContainerWorld {
    pub fn select(&mut self, blueprint: ScenarioBlueprint) {
        self.blueprint = Some(blueprint);
    }

    pub fn instantiate_selected(&mut self) {
        match self
            .blueprint
            .expect("scenario blueprint must be configured in Given step")
        {
            ScenarioBlueprint::SharedSingletons => {
                self.app_container = Some(<AppContainer as snapfit::Container>::new());
            }
            ScenarioBlueprint::MultiDatabase => {
                self.multi_db_container =
                    Some(<multi_db::AppContainer as snapfit::Container>::new());
            }
            ScenarioBlueprint::TypedFields => {
                self.typed_fields_container = Some(TypedFieldsContainer::new());
            }
            ScenarioBlueprint::DerivesBeforeAttribute => {
                self.derived_container = Some(Box::new(DerivedBeforeContainer::new()));
            }
            ScenarioBlueprint::DerivesAfterAttribute => {
                self.derived_container = Some(Box::new(DerivedAfterContainer::new()));
            }
            ScenarioBlueprint::UnitStructNamedField => {
                self.unit_struct_named_field = Some(UnitStructNamedFieldContainer::new());
            }
            ScenarioBlueprint::LayeredShop => {
                self.layered_shop = Some(LayeredShopContainer::new());
            }
        }
    }

    pub fn layered_shop(&self) -> &LayeredShopContainer {
        self.layered_shop
            .as_ref()
            .expect("LayeredShopContainer must be instantiated before Then assertions")
    }

    pub fn app_container(&self) -> &AppContainer {
        self.app_container
            .as_ref()
            .expect("AppContainer must be instantiated before Then assertions")
    }

    pub fn multi_db_container(&self) -> &multi_db::AppContainer {
        self.multi_db_container
            .as_ref()
            .expect("multi_db::AppContainer must be instantiated before Then assertions")
    }

    pub fn typed_fields_container(&self) -> &TypedFieldsContainer {
        self.typed_fields_container
            .as_ref()
            .expect("TypedFieldsContainer must be instantiated before Then assertions")
    }

    pub fn derived_container(&self) -> &dyn DerivedContainer {
        self.derived_container
            .as_deref()
            .expect("a derived container must be instantiated before Then assertions")
    }

    pub fn unit_struct_named_field(&self) -> &UnitStructNamedFieldContainer {
        self.unit_struct_named_field
            .as_ref()
            .expect("UnitStructNamedFieldContainer must be instantiated before Then assertions")
    }

    /// Builds the ordered container and keeps the order its values were built in.
    pub fn instantiate_ordered(&mut self) {
        ordered::take_built();
        let _container = <ordered::OrderedContainer as snapfit::Container>::new();
        self.construction_order = ordered::take_built();
    }

    pub fn construction_order(&self) -> &[&'static str] {
        &self.construction_order
    }

    pub fn instantiate_checkout(&mut self) {
        self.checkout_container = Some(<checkout::CheckoutContainer as snapfit::Container>::new());
    }

    pub fn checkout_container(&self) -> &checkout::CheckoutContainer {
        self.checkout_container
            .as_ref()
            .expect("CheckoutContainer must be instantiated before Then assertions")
    }

    pub fn plant_stale_library(&mut self) {
        self.stale_library = Some(StaleLibrary::plant());
    }
}

impl std::fmt::Debug for ContainerWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContainerWorld")
            .field("blueprint", &self.blueprint)
            .field("app_container_initialized", &self.app_container.is_some())
            .field(
                "multi_db_container_initialized",
                &self.multi_db_container.is_some(),
            )
            .field("selected_fixture", &self.selected_fixture)
            .field("compile_outcome", &self.compile_outcome)
            .finish()
    }
}
