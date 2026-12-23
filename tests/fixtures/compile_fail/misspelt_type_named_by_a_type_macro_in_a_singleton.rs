use snapfit::container;
use std::sync::Arc;

macro_rules! config_type {
    () => {
        Confg
    };
}

#[container]
pub struct Shop {
    #[singleton]
    config: Arc<config_type!()>,
}
