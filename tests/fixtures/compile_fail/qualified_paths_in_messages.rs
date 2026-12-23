use std::sync::Arc;
use snapfit::container;

pub trait Store {}

#[container]
pub struct App {
    #[singleton(implementation = (u8, <Vec<u8> as IntoIterator>::Item, _))]
    store: Arc<dyn Store>,
    #[singleton(implementation = (Box<dyn Iterator<Item: (Clone)>>, impl (Fn(u8)), [u8; (2)]))]
    other: Arc<dyn Store>,
}

pub struct Report;
impl Report { pub fn new() -> Self { Self } }

#[container]
pub struct Contexts {
    #[transient(context = &'b <Vec<u8> as IntoIterator>::Item)]
    item: Report,
    #[transient(context = (&'b <Vec<u8> as IntoIterator>::Item, u8))]
    pair: Report,
}
