use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Self { Self }
}
pub struct Session;
impl Session {
    pub async fn new() -> Self { Self }
}

#[container]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
    #[transient(async = true)]
    session: Session,
}
