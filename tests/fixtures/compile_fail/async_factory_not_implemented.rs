use snapfit::container;
use std::sync::Arc;

pub struct Pantry;

#[container]
pub struct Kitchen {
    #[singleton(async = true, build = factory)]
    pantry: Arc<Pantry>,
}
