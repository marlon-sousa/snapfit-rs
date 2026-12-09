use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Metrics;

#[container]
pub struct AppContainer {
    #[r#cfg_attr(feature = "metrics", allow(dead_code))]
    #[singleton]
    metrics: Arc<Metrics>,
}
