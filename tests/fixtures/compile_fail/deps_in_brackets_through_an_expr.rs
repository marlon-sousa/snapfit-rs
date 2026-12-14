use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

macro_rules! app {
    ($deps:expr, $build:expr) => {
        #[container]
        pub struct App {
            #[singleton]
            config: Arc<Config>,
            #[singleton(deps $deps)]
            cache: Arc<Config>,
            #[singleton(build $build)]
            pool: Arc<Config>,
        }
    };
}

app!([config], (default));
