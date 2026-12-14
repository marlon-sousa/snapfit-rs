use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn open() -> Result<Clock, std::io::Error> { Ok(Clock) }
}

#[container]
pub struct Shop {
    #[singleton(build = constructor(open))]
    clock: Arc<Clock>,
}
