use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Self { Self }
}
pub struct Floor;
impl Floor {
    pub fn new(_c: Arc<Clock>) -> Self { Self }
}

#[container]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
    #[singleton(deps = [clock])]
    floor: Arc<Floor>,
}
