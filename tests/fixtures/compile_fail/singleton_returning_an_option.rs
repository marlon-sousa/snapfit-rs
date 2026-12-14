use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn new() -> Option<Clock> { Some(Clock) }
}

#[container]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
}
