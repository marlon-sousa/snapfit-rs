use std::sync::Arc;
use snapfit::container;

#[derive(Clone)]
pub struct Config;
impl Config { pub fn new() -> Self { Self } }

pub struct Db;
impl Db { pub fn new(_count: u32) -> Self { Self } }

macro_rules! app {
    ($config:ty) => {
        #[container]
        pub struct App {
            #[singleton]
            config: $config,

            #[singleton(deps = [config])]
            db: Arc<Db>,
        }
    };
}

app!(Config);
