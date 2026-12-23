//! A hand-written builder whose setters take `&mut self` and whose async
//! finishes borrow the builder, building async singletons and transients,
//! fallible or not, built one after another, concurrently, as joined fresh
//! values and under `field_defaults(async = true)`: the builder, a
//! temporary, lives until its finish is awaited, wherever it is built.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

pub struct Oven;

#[derive(Default)]
pub struct OvenBuilder {
    config: Option<Arc<Config>>,
}

impl Oven {
    pub fn builder() -> OvenBuilder {
        OvenBuilder::default()
    }
}

impl OvenBuilder {
    pub fn config(&mut self, config: Arc<Config>) -> &mut Self {
        self.config = Some(config);
        self
    }

    pub async fn build(&self) -> Oven {
        let _ = &self.config;
        Oven
    }

    pub async fn try_build(&self) -> Result<Oven, String> {
        let _ = &self.config;
        Ok(Oven)
    }
}

pub struct Meal;

impl Meal {
    pub fn new(_oven: Oven, _checked: Oven) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Bakery {
    #[singleton(build = default)]
    config: Arc<Config>,

    #[singleton(deps = [config], build = builder, async = true)]
    oven: Arc<Oven>,

    #[transient(deps = [config], build = builder, async = true)]
    spare: Oven,
}

#[snapfit::container(concurrent_build = true)]
pub struct Kitchen {
    #[singleton(build = default)]
    config: Arc<Config>,

    #[singleton(deps = [config], build = builder, async = true)]
    oven: Arc<Oven>,

    #[singleton(deps = [config], build = builder(finish = try_build), async = true, fallible = true)]
    checked_oven: Arc<Oven>,

    #[transient(deps = [config], build = builder, async = true)]
    spare: Oven,

    #[transient(deps = [config], build = builder(finish = try_build), async = true, fallible = true)]
    checked_spare: Oven,

    #[transient(deps = [spare, checked_spare])]
    meal: Meal,
}

#[snapfit::container(field_defaults(async = true))]
pub struct Canteen {
    #[singleton(build = default, async = false)]
    config: Arc<Config>,

    #[transient(deps = [config], build = builder)]
    spare: Oven,

    #[transient(deps = [config], build = builder)]
    other: Oven,

    #[transient(deps = [spare, other], async = false)]
    meal: Meal,
}

/// Builds each container and each value, through getters and providers.
pub async fn baked() -> Result<(), snapfit::BuildError> {
    let bakery = Bakery::new().await;
    let _ = (bakery.get_oven(), bakery.get_spare().await);
    let _ = bakery.get_spare_provider().get().await;
    let kitchen = Kitchen::try_new().await?;
    let _ = (kitchen.get_oven(), kitchen.get_checked_oven());
    let _ = kitchen.try_get_meal().await;
    let _ = kitchen.get_meal_provider().get().await;
    let canteen = Canteen::new();
    let _ = canteen.get_meal().await;
    Ok(())
}
