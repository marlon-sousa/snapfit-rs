use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config {
    pub fn new() -> Self { Self }
    pub fn open() -> Self { Self }
}

#[container(
    field_defaults(
        async[true] = true,
        fallible = maybe,
    ),
    concurrent_build = maybe,
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(leaf_build = constructor{open}))]
pub struct Braced {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(leaf_build = builder{start = open}))]
pub struct Builder {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(leaf_build[default]))]
pub struct Bracketed {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(leaf_build = factory{x = y}))]
pub struct Factory {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(fallible = true) = x)]
pub struct Assigned {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(build = builder{start = open}))]
pub struct NotTaken {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(fallible = true) =)]
pub struct Nothing {
    #[singleton]
    config: Arc<Config>,
}

#[container(leaf_build = constructor{start = open})]
pub struct Outside {
    #[singleton]
    config: Arc<Config>,
}

#[container(field_defaults(
    async[true] = true,
    async = true,
))]
pub struct Again {
    #[singleton]
    config: Arc<Config>,
}
