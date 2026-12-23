use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Database {}
pub struct Postgres;
pub struct Sqlite;

pub struct Config;
pub struct Cache;
pub struct Pool;

#[container]
#[static_dispatch_for{Database as Db,,}]
#[extend_static_dispatch[Db,, [Postgres,, Sqlite]]]
pub struct App {
    #[singleton]
    config: Arc<Config>,
    #[singleton[build = default,, deps = [config]]]
    cache: Arc<Cache>,
    #[singleton{, deps = [config,, cache],}]
    pool: Arc<Pool>,
}
