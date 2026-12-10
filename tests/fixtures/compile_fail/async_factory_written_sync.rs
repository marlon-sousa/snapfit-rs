use std::sync::Arc;
use snapfit::container;

pub struct Pantry;

#[container]
pub struct Kitchen {
    #[singleton(async = true, build = factory)]
    pantry: Arc<Pantry>,
}

impl KitchenFactories for Kitchen {
    fn build_pantry(_inputs: KitchenPantryInputs) -> Arc<Pantry> {
        Arc::new(Pantry)
    }
}
