use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub fn new() -> Result<Clock, std::io::Error> { Ok(Clock) }
}
pub struct Ledger;
impl Ledger {
    pub fn open() -> Option<Ledger> { Some(Ledger) }
}
pub struct Receipt;
impl Receipt {
    pub fn new() -> Result<Receipt, std::io::Error> { Ok(Receipt) }
}

#[container]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
    #[singleton(build = constructor(open))]
    ledger: Arc<Ledger>,
    #[transient]
    receipt: Receipt,
}
