use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

macro_rules! app {
    ($value:expr, $default:expr) => {
        #[container(field_defaults(fallible $default))]
        pub struct App {
            #[singleton(async $value)]
            config: Arc<Config>,
        }
    };
}

app!((true), [false]);
