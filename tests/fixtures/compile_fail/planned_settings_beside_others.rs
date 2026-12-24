use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate = snapfit,
    concurrent_build = false,
    introspection = true,
    parent = Root,
    parent = Root,
)]
pub struct App {
    #[singleton(deps = [confog])]
    config: Arc<Config>,
}

macro_rules! child {
    ($name:ident, $setting:meta) => {
        #[container($setting)]
        pub struct $name {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

child!(Request, parent = Root);

macro_rules! child_of_root {
    ($name:ident) => {
        #[container(parent = Root)]
        pub struct $name {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

child_of_root!(Session);

#[container(introspection = true, parent = Root)]
pub struct Generic<T> {
    #[singleton]
    config: Arc<T>,
}

#[container(
    introspection = true,
    introspection = false,
)]
pub struct Unsure {
    #[singleton]
    config: Arc<Config>,
}

#[container(
    introspection = false,
    introspection = true,
)]
pub struct Opposite {
    #[singleton]
    config: Arc<Config>,
}
