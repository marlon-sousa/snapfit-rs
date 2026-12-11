use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Result<Clock, std::io::Error> { Ok(Clock) }
}

#[container]
pub struct Shop {
    #[transient(async = true)]
    clock: Clock,
}
