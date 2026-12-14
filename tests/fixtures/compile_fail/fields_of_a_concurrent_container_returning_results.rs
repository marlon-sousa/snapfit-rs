use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock { pub fn new() -> Result<Clock, std::io::Error> { Ok(Clock) } }
pub struct Ledger;
impl Ledger { pub async fn open() -> Option<Ledger> { Some(Ledger) } }
pub struct Till;
impl Till { pub fn new(_clock: Clock) -> Till { Till } }
#[derive(Default, Clone)]
pub struct Settings;
pub struct Receipt;
impl Receipt {
    pub async fn new(_till: Till) -> Result<Result<Receipt, String>, String> { Ok(Ok(Receipt)) }
}

#[container(concurrent_build = true)]
pub struct Shop {
    #[singleton(build = default)]
    settings: Settings,
    #[singleton(async = true, build = constructor(open))]
    ledger: Arc<Ledger>,
    #[transient]
    clock: Clock,
    #[transient(deps = [clock])]
    till: Till,
    #[transient(async = true, fallible = true, deps = [till])]
    receipt: Receipt,
}
