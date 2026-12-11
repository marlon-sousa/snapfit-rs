use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

macro_rules! app {
    ($($attribute:meta),*) => {
        #[container]
        pub struct App {
            $(#[$attribute])*
            config: Arc<Config>,
        }
    };
}

app!(
    singleton(build = default, fallible = maybe),
    transient(build = default, fallible = maybe)
);
