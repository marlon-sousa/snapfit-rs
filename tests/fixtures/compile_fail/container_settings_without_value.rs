use snapfit::container;

#[derive(Clone)]
pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate,
    concurrent_build,
    leaf_build,
    field_defaults,
)]
pub struct App {
    #[singleton]
    config: Config,
}
