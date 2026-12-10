use std::sync::Arc;
use snapfit::container;

pub struct Config;

#[container]
#[container(crate = snapfit)]
pub struct TwiceDeclaredContainer {
    #[singleton]
    config: Arc<Config>,
}
