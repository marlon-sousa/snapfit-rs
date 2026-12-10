use snapfit::container;

#[derive(Clone)]
pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate = snapfit,
    field_defaults(
        async,
        fallible = 1,
        bogus,
        async = false,
        leaf_build = factory,
    ),
)]
pub struct App {
    #[singleton]
    config: Config,
}

#[container(field_defaults = true)]
pub struct Shop {
    #[singleton]
    config: Config,
}

#[container(field_defaults[async = true])]
pub struct Stall {
    #[singleton]
    config: Config,
}

#[container(field_defaults{async = true})]
pub struct Booth {
    #[singleton]
    config: Config,
}
