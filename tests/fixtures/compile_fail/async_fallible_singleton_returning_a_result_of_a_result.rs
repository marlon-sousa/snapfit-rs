use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Result<Result<Clock, std::io::Error>, std::io::Error> { Ok(Ok(Clock)) }
}

#[container]
pub struct Shop {
    #[singleton(async = true, fallible = true)]
    clock: Arc<Clock>,
}
