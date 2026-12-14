use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock { pub async fn new() -> Result<Clock, std::io::Error> { Ok(Clock) } }
pub struct Till;
impl Till { pub async fn new(_clock: Clock) -> Till { Till } }
pub struct Bell;
impl Bell { pub async fn new() -> Result<Option<Bell>, String> { Ok(None) } }

macro_rules! shop {
    ($clock:ty, $bell:ty) => {
        #[container(concurrent_build = true)]
        pub struct Shop {
            #[transient(async = true)]
            clock: $clock,
            #[transient(async = true, deps = [clock])]
            till: Till,
            #[singleton(async = true, fallible = true)]
            bell: Arc<$bell>,
        }
    };
}

shop!(Clock, Bell);
