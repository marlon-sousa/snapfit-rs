use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Result<Clock, std::io::Error> { Ok(Clock) }
}
pub struct Till;
impl Till { pub async fn new(_clock: Clock) -> Till { Till } }

#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(async = true)]
    clock: Clock,
    #[transient(async = true, deps = [clock])]
    till: Till,
}
