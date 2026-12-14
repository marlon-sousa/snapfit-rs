use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn new() -> Result<Clock, std::io::Error> { Ok(Clock) }
}

#[container]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
}
