//! A hand-written builder whose setters take `&mut self` and whose async
//! finish borrows the builder, building an async singleton and an async
//! transient: the builder, a temporary, lives until its finish is awaited,
//! in the container's `new`, the transient's getter and its provider's `get`.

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

/// Builds the bakery and a spare oven through its getter and its provider.
pub async fn baked() -> (Arc<Oven>, Oven, Oven) {
    let bakery = Bakery::new().await;
    let spare = bakery.get_spare().await;
    let provided = bakery.get_spare_provider().get().await;
    (bakery.get_oven(), spare, provided)
}
