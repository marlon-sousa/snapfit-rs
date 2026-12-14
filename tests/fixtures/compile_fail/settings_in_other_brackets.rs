use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }
pub trait Store {}
pub struct Disk;
impl Disk { pub fn new() -> Self { Self } }
impl Store for Disk {}

#[container]
pub struct App {
    #[singleton[build = default]]
    config: Arc<Config>,
    #[singleton(deps[config])]
    cache: Arc<Config>,
    #[singleton(
        deps{config},
        fallible{true},
    )]
    pool: Arc<Config>,
    #[singleton(implementation{Disk})]
    store: Arc<dyn Store>,
    #[transient(context[Config], error{Config})]
    report: Config,
}
