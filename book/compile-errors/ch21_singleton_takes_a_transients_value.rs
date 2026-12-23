use snapfit::container;
use std::sync::Arc;
use std::time::SystemTime;

pub struct Clock {
    pub time: SystemTime,
}

impl Clock {
    pub fn new() -> Self {
        Self {
            time: SystemTime::now(),
        }
    }
}

pub struct Till {
    pub clock: Clock,
}

impl Till {
    pub fn new(clock: Clock) -> Self {
        Self { clock }
    }
}

#[container]
pub struct Shop {
    #[transient]
    clock: Clock,

    #[singleton(deps = [clock])]
    till: Arc<Till>,
}

fn main() {}
