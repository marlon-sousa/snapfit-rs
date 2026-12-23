use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

#[derive(Default)]
pub struct Report;

#[container(
    mode = "async",
    mode = "sync",
    concurent_build = true,
    parrent = App,
    field_defaults(
        build = default,
        falible = true,
        falible = false,
        "async",
    ),
)]
pub struct Shop {
    #[singleton(
        contxt = Config,
        leaf_build = default,
    )]
    config: Arc<Config>,
    #[transient(
        contxt = Config,
        mode = "async",
        mode = "sync",
    )]
    report: Report,
}
