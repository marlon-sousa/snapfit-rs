use snapfit::container;
use std::sync::Arc;

#[container]
#[derive(Debug, Clone)]
pub struct Shop {
    #[singleton]
    config: Arc<Confg>,
}
