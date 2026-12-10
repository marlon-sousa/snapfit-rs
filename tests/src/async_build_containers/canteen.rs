//! An async factory that can fail, and fails.

use std::error::Error;
use std::sync::Arc;

use snapfit::container;

pub struct Stove;

async fn light_the_stove() -> Result<Stove, &'static str> {
    Err("the stove did not light")
}

#[container]
pub struct Canteen {
    #[singleton(async = true, fallible = true, build = factory)]
    stove: Arc<Stove>,
}

impl CanteenFactories for Canteen {
    async fn build_stove(
        _inputs: CanteenStoveInputs,
    ) -> Result<Arc<Stove>, Box<dyn Error + Send + Sync>> {
        Ok(Arc::new(light_the_stove().await?))
    }
}
