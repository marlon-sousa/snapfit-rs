use std::sync::Arc;
use snapfit::container;

pub trait Store {}
pub struct Postgres;
impl Store for Postgres {}
impl Postgres { pub fn new() -> Self { Self } }

#[container]
pub struct App {
    #[singleton(implementation([Postgres]))]
    store: Arc<dyn Store>,
    #[singleton(implementation([u8; 4]))]
    other_store: Arc<dyn Store>,
    #[singleton(implementation([dyn Store]))]
    third_store: Arc<dyn Store>,
}
