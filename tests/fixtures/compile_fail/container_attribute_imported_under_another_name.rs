use std::sync::Arc;
use snapfit as di;
use snapfit::container;
use snapfit::container as wired;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container]
#[wired]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}

#[di::container]
#[di::container]
pub struct ThroughAPathNoCrateGives {
    #[singleton]
    config: Arc<Config>,
}

#[container]
#[di::container(crate = "di")]
pub struct ThroughAQuotedCrate {
    #[singleton]
    config: Arc<Config>,
}
