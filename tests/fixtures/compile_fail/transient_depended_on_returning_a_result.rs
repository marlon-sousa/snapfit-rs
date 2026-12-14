use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn new() -> Result<Clock, std::io::Error> { Ok(Clock) }
}
pub struct Till;
impl Till { pub fn new(_clock: Clock) -> Till { Till } }

#[container]
pub struct Shop {
    #[transient]
    clock: Clock,
    #[transient(deps = [clock])]
    till: Till,
}
