use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;
pub struct Cache;
impl Cache { pub fn new(_: Arc<Config>) -> Self { Self } }
pub trait Store: Send + Sync {}
pub struct Postgres;
impl Store for Postgres {}

#[container]
pub struct App {
    #[singleton(build = default)]
    config: Arc<Config>,
    #[singleton(deps(cnfig))]
    cache: Arc<Cache>,
    #[singleton(deps[config, config])]
    other_cache: Arc<Cache>,
    #[singleton(deps{a::b})]
    third_cache: Arc<Cache>,
    #[singleton(build = factory, implementations{Postgres})]
    store: Arc<dyn Store>,
}
