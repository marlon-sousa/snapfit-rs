use snapfit::container;
use std::sync::Arc;

pub struct Pantry;

pub struct Order;

#[container]
#[deprecated]
pub struct Shop {
    #[singleton(async = true, build = factory)]
    pantry: Arc<Pantry>,
    #[transient(async = true, build = factory)]
    order: Order,
}
