use std::fmt::Display;
use snapfit::container;
pub struct Clock;
impl Clock {
    pub async fn new() -> Self {
        Self
    }
}
pub fn make(_clock: Clock) -> impl Display {
    1_u32
}
#[container]
pub struct Shop {
    #[transient(async = true)]
    clock: Clock,
    #[transient(deps = [clock], build = constructor(make))]
    greeting: impl Display,
}
