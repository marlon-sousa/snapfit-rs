use std::sync::Arc;
use snapfit::container;

pub struct Database;
pub struct Cache;
pub struct Queue;

#[container]
pub struct AsyncSettingsContainer {
    #[singleton(async, build = constructor(connect))]
    db: Arc<Database>,
    #[singleton(async = "true")]
    cache: Arc<Cache>,
    #[singleton(async(true))]
    queue: Arc<Queue>,
}
