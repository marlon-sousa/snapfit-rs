use snapfit::container;

#[derive(Clone)]
pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate = snapfit,
    crate = snapfit,
    crate = snapfit,
    concurrent_build = a < b,
    introspection = c > ::D,
)]
pub struct App {
    #[singleton]
    config: Config,
    #[singleton(fallible = false, fallible = false, fallible = false, build = a < b, deps = c > ::D)]
    cache: Config,
}
