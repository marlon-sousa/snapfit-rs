use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

macro_rules! pantry {
    ($value:expr) => {
        #[container(leaf_build = $value)]
        pub struct Pantry {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

pantry!(default);
