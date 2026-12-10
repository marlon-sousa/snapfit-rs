use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

macro_rules! pantry {
    ($($setting:tt)*) => {
        #[container($($setting)*)]
        pub struct Pantry {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

pantry!(leaf_build = default);
