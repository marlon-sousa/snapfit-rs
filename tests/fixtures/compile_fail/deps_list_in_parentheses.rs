use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;
pub struct Cache;
impl Cache { pub fn new(_: Arc<Config>) -> Self { Self } }

#[container]
pub struct App {
    #[singleton(build = default)]
    config: Arc<Config>,
    #[singleton(deps([config]))]
    cache: Arc<Cache>,
    #[singleton(deps([config], [cache]))]
    other_cache: Arc<Cache>,
    #[singleton(deps(config; 4))]
    third_cache: Arc<Cache>,
    #[singleton(deps(config + 1))]
    fourth_cache: Arc<Cache>,
}
