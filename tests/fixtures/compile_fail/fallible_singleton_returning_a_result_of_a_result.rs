use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn new() -> Result<Result<Clock, std::io::Error>, std::io::Error> { Ok(Ok(Clock)) }
}

#[container]
pub struct Shop {
    #[singleton(fallible = true)]
    clock: Arc<Clock>,
}
