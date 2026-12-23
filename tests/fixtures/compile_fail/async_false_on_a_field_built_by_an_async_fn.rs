use std::sync::Arc;
use snapfit::container;

pub struct Clock;

impl Clock {
    pub async fn new() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton(async = false)]
    clock: Arc<Clock>,
}
