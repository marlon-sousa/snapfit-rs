use snapfit::container;
use std::sync::Arc;

#[container]
#[deprecated]
pub struct Shop {
    #[singleton]
    config: Arc<Confg>,

    #[singleton(build = default)]
    defaults: Arc<Confg>,
}
