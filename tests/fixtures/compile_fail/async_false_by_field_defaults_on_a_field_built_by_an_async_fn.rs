use std::sync::Arc;
use snapfit::container;

pub struct Clock;

impl Clock {
    pub async fn new() -> Self {
        Self
    }
}

#[container(field_defaults(async = false))]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
}
