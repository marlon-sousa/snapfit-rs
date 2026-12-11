use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

macro_rules! app {
    ($($settings:meta),*) => {
        #[container]
        pub struct App {
            $(#[singleton(build = default, $settings)])*
            config: Arc<Config>,
        }
    };
}

app!(build = default, build = default);
