use std::sync::Arc;
use snapfit::container;

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

#[container(field_defaults(async = true))]
pub struct Station {
    #[singleton]
    clock: Arc<Clock>,
}
