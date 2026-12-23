use snapfit::container;
use std::sync::Arc;

#[container]
pub struct Shop {
    #[singleton(build = default)]
    name: Arc<&str>,
}
