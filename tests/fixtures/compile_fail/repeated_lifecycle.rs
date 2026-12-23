use std::sync::Arc;
use snapfit::container;

pub struct Config;

#[container]
pub struct RepeatedLifecycleContainer {
    #[singleton]
    #[singleton]
    config: Arc<Config>,
}
