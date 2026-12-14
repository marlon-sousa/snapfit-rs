use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn open() -> Result<Clock, std::io::Error> { Ok(Clock) }
}

#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
}
