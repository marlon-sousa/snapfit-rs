use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;
pub struct Cache;
impl Cache { pub fn new(_: Arc<Config>) -> Self { Self } }
pub trait Store: Send + Sync {}
pub struct Report;

#[container]
pub struct App {
    #[singleton(build = default)]
    config: Arc<Config>,
    #[singleton(deps(config + 1, parent()))]
    cache: Arc<Cache>,
    #[singleton(implementation[dyn Store])]
    store: Arc<dyn Store>,
    #[singleton(build = factory, implementations{Postgres, impl Store})]
    other_store: Arc<dyn Store>,
    #[transient(context(impl Fn()), fallible = true, error{"io"})]
    report: Report,
}
