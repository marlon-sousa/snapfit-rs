use std::cell::Cell;
use std::future::Future;
use std::io;
use std::sync::Arc;

use snapfit::container;

#[derive(Clone)]
pub struct Counter(Cell<u32>);
impl Counter {
    pub async fn load() -> Self { Self(Cell::new(0)) }
    pub async fn read() -> Result<Self, io::Error> { Ok(Self::load().await) }
}
pub struct Till;
impl Till {
    pub fn new(_counter: Counter) -> Self { Self }
    pub async fn open(_counter: Counter) -> Self { Self }
}
pub struct Receipt;
impl Receipt { pub fn new(_counter: Counter) -> Self { Self } }
pub struct Desk;
impl Desk { pub fn new(_receipts: SharedThroughAProviderReceiptProvider) -> Self { Self } }
pub struct Printer;
impl Printer { pub fn new(_receipts: SequentialThroughAProviderReceiptProvider) -> Self { Self } }

#[container]
pub struct Sequential {
    #[singleton(async = true, build = constructor(load))]
    counter: Counter,
    #[singleton(async = true, deps = [counter], build = constructor(open))]
    till: Arc<Till>,
    #[singleton(async = true, deps = [counter], build = constructor(open))]
    second_till: Arc<Till>,
}

#[container]
pub struct SequentialThroughAProvider {
    #[singleton(async = true, build = constructor(load))]
    counter: Counter,
    #[transient(deps = [counter])]
    receipt: Receipt,
    #[singleton(deps = [receipt])]
    printer: Arc<Printer>,
    #[singleton(async = true, build = constructor(load))]
    second_counter: Counter,
}

#[container(concurrent_build = true)]
pub struct ReadByATransientAlone {
    #[singleton(async = true, build = constructor(load))]
    counter: Counter,
    #[transient(deps = [counter])]
    receipt: Receipt,
}

#[container(concurrent_build = true)]
pub struct Unshared {
    #[singleton(async = true, build = constructor(load))]
    counter: Counter,
}

#[container(concurrent_build = true)]
pub struct Shared {
    #[singleton(async = true, build = constructor(load))]
    counter: Counter,
    #[singleton(deps = [counter])]
    till: Arc<Till>,
}

#[container(concurrent_build = true)]
pub struct SharedThroughAProvider {
    #[singleton(async = true, build = constructor(load))]
    counter: Counter,
    #[transient(deps = [counter])]
    receipt: Receipt,
    #[singleton(deps = [receipt])]
    desk: Arc<Desk>,
}

#[container]
pub struct FallibleSequential {
    #[singleton(async = true, fallible = true, build = constructor(read))]
    counter: Counter,
    #[singleton(async = true, deps = [counter], build = constructor(open))]
    till: Arc<Till>,
}

#[container(concurrent_build = true)]
pub struct FallibleUnshared {
    #[singleton(async = true, fallible = true, build = constructor(read))]
    counter: Counter,
}

#[container(concurrent_build = true)]
pub struct FallibleShared {
    #[singleton(async = true, fallible = true, build = constructor(read))]
    counter: Counter,
    #[singleton(deps = [counter])]
    till: Arc<Till>,
}

fn spawn(_task: impl Future + Send) {}

pub fn start() {
    spawn(Sequential::new());
    spawn(SequentialThroughAProvider::new());
    spawn(ReadByATransientAlone::new());
    spawn(Unshared::new());
    spawn(FallibleSequential::try_new());
    spawn(FallibleUnshared::try_new());
    spawn(Shared::new());
    spawn(SharedThroughAProvider::new());
    spawn(FallibleShared::try_new());
}
