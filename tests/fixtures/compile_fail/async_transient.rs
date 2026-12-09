use std::sync::Arc;
use snapfit::container;

pub struct Config;
pub struct Request;

impl Request {
    pub async fn new(_config: Arc<Config>) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
    #[transient(deps = [config], async = true)]
    request: Request,
}
