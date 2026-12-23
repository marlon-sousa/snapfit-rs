use std::sync::Arc;
use snapfit::container;

pub trait Store {}

#[container]
pub struct App {
    #[singleton(build = factory, implementations{[Postgres]})]
    first: Arc<dyn Store>,
    #[singleton(build = factory, implementations[[Postgres, Sqlite],])]
    second: Arc<dyn Store>,
    #[singleton(build = factory, implementations{[]})]
    third: Arc<dyn Store>,
    #[singleton(build = factory, implementations[u8; 4])]
    fourth: Arc<dyn Store>,
    #[singleton(build = factory, implementations{Postgres; Sqlite; Mysql})]
    fifth: Arc<dyn Store>,
    #[singleton(build = factory, implementations{dyn Store})]
    sixth: Arc<dyn Store>,
}
