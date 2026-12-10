use snapfit::container;

#[derive(Clone)]
pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate = snapfit,
    introspection = false,
    field_defaults(leaf_build = default),
    crate = snapfit,
    introspection = "on",
    field_defaults(leaf_build = default),
    crate = snapfit,
    introspection = 3,
)]
pub struct App {
    #[singleton]
    config: Config,
}
