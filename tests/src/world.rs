use compile_outcomes::Outcome;
use cucumber::{Parameter, World};
use strum::EnumString;

use crate::build_world::BuildContainers;
use crate::codegen_containers::unit_struct_named_field::UnitStructNamedFieldContainer;
use crate::codegen_containers::{
    DerivedAfterContainer, DerivedBeforeContainer, DerivedContainer, TypedFieldsContainer,
};
use crate::containers::{AppContainer, checkout, multi_db, ordered};
use crate::stale_library::StaleLibrary;
#[cfg(feature = "unstable")]
use crate::unstable_world::UnstableContainers;

mod fixtures;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioBlueprint {
    SharedSingletons,
    MultiDatabase,
    TypedFields,
    DerivesBeforeAttribute,
    DerivesAfterAttribute,
    UnitStructNamedField,
    #[cfg(feature = "unstable")]
    AsyncShop,
    #[cfg(feature = "unstable")]
    LayeredShop,
}

/// The side of `#[container]` a container's derives are written on, as a
/// scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "placement", regex = "before|after")]
pub enum Placement {
    Before,
    After,
}

impl Placement {
    /// The scenario whose container derives Clone and Debug on this side.
    pub fn blueprint(self) -> ScenarioBlueprint {
        match self {
            Self::Before => ScenarioBlueprint::DerivesBeforeAttribute,
            Self::After => ScenarioBlueprint::DerivesAfterAttribute,
        }
    }
}

#[derive(Default, World, derive_more::Debug)]
pub struct ContainerWorld {
    blueprint: Option<ScenarioBlueprint>,
    #[debug(skip)]
    app_container: Option<AppContainer>,
    #[debug(skip)]
    multi_db_container: Option<multi_db::AppContainer>,
    #[debug(skip)]
    typed_fields_container: Option<TypedFieldsContainer>,
    #[debug(skip)]
    derived_container: Option<Box<dyn DerivedContainer>>,
    #[debug(skip)]
    unit_struct_named_field: Option<UnitStructNamedFieldContainer>,
    selected_fixture: Option<String>,
    compile_outcome: Option<&'static Outcome>,
    #[debug(skip)]
    stale_library: Option<StaleLibrary>,
    construction_order: Vec<&'static str>,
    #[debug(skip)]
    checkout_container: Option<checkout::CheckoutContainer>,
    #[debug(skip)]
    pub built: BuildContainers,
    #[cfg(feature = "unstable")]
    #[debug(skip)]
    pub unstable: UnstableContainers,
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
            #[cfg(feature = "unstable")]
            ScenarioBlueprint::AsyncShop => {
                panic!("async containers are initialized with initialize_async_selected()")
            }
            #[cfg(feature = "unstable")]
            ScenarioBlueprint::LayeredShop => self.unstable.new_layered_shop(),
        }
    }

    #[cfg(feature = "unstable")]
    pub async fn initialize_async_selected(&mut self) {
        self.unstable.init_async_shop().await;
    }

    #[cfg(feature = "unstable")]
    pub async fn initialize_depot(&mut self) {
        self.unstable.init_depot().await;
    }

    #[cfg(feature = "unstable")]
    pub fn unstable(&self) -> &UnstableContainers {
        &self.unstable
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
