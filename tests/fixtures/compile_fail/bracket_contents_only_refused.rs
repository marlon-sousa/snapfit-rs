use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Store {}
pub struct Postgres;
impl Store for Postgres {}
pub struct Report;

#[container]
#[static_dispatch_for(Store as Db)]
pub struct EmptyList {
    #[singleton(build = factory, implementations([]))]
    store: Arc<Db>,
}

#[container]
pub struct NoComma {
    #[singleton(build = factory, implementations{"Postgres" Sqlite})]
    store: Arc<dyn Store>,
}

#[container]
pub struct ContextArray {
    #[transient(context(impl Fn(); 4))]
    report: Report,
}

#[container]
pub struct ErrorArray {
    #[transient(fallible = true, error(Foo Bar; 4))]
    report: Report,
}

#[container]
pub struct ArrayListed {
    #[singleton(build = factory, implementations[[u8; 4]])]
    store: Arc<dyn Store>,
}

#[container]
pub struct ArrayToImplementation {
    #[singleton(implementation([u8; 4]))]
    report: Arc<Report>,
}

#[container]
pub struct ListToImplementation {
    #[singleton(implementation([Postgres]))]
    report: Arc<Report>,
}
