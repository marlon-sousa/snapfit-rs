use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

macro_rules! pantry {
    ($($settings:tt)*) => {
        #[container($($settings)*)]
        pub struct Pantry {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

pantry!(mode = "async", leaf_build = default);
