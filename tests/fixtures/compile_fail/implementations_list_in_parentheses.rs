use std::sync::Arc;
use snapfit::container;

pub trait Store {}

#[container]
pub struct App {
    #[singleton(build = factory, implementations([Postgres]))]
    first: Arc<dyn Store>,
    #[singleton(build = factory, implementations(Postgres; 4))]
    second: Arc<dyn Store>,
    #[singleton(build = factory, implementations([dyn Store]))]
    third: Arc<dyn Store>,
}
