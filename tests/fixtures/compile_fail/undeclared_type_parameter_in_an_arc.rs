use snapfit::container;
use std::sync::Arc;

#[container]
pub struct Shop {
    #[singleton]
    config: Arc<T>,
}
