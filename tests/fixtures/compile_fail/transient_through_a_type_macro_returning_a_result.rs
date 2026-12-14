use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn new() -> Result<Clock, std::io::Error> { Ok(Clock) }
}

macro_rules! clock_type { () => { Clock }; }

#[container]
pub struct Shop {
    #[transient]
    clock: clock_type!(),
}
