use std::sync::Arc;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[snapfit::static_dispatch[crate = "snapfit"]]
pub trait Database {
    fn name(&self) -> &'static str;
}

#[snapfit::container{concurrent_build[true]}]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}
