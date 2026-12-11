use std::sync::Arc;
use snapfit::container;

pub trait Store {}

#[container]
pub struct App {
    #[singleton(implementation{u8; 4})]
    store: Arc<dyn Store>,
}
