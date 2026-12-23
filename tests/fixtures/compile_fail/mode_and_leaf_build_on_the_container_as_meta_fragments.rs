use std::sync::Arc;
use snapfit::container;
#[derive(Default)]
pub struct Config;
macro_rules! pantry {
    ($a:meta, $b:meta) => {
        #[container($a, $b)]
        pub struct Pantry {
            #[singleton]
            config: Arc<Config>,
        }
    };
}
pantry!(mode = "async", leaf_build = default);
