use std::error::Error;
use std::sync::Arc;
use snapfit::container;

pub struct Pantry;

#[container]
pub struct Kitchen {
    #[singleton(fallible = true, build = factory)]
    pantry: Arc<Pantry>,
}

impl KitchenFactories for Kitchen {
    async fn build_pantry(_inputs: KitchenPantryInputs) -> Result<Arc<Pantry>, Box<dyn Error + Send + Sync>> {
        Ok(Arc::new(Pantry))
    }
}
