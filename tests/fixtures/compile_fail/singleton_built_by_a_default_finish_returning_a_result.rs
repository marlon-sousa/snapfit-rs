use std::sync::Arc;
use snapfit::container;

pub struct Clock;
pub struct ClockBuilder;
impl Clock { pub fn builder() -> ClockBuilder { ClockBuilder } }
impl ClockBuilder {
    pub fn build(self) -> Result<Clock, std::io::Error> { Ok(Clock) }
}

#[container]
pub struct Shop {
    #[singleton(build = builder)]
    clock: Arc<Clock>,
}
