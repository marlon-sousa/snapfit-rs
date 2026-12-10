use std::sync::Arc;
use snapfit::container;

pub trait Store {}

#[container]
pub struct App {
    #[singleton(implementation = ::std::vec::Vec<_>)]
    store: Arc<dyn Store>,
}

pub struct Report;
impl Report { pub fn new() -> Self { Self } }

#[container]
pub struct Contexts {
    #[transient(context = &'b ::std::path::Path)]
    path: Report,
    #[transient(context = &'b Box<dyn Fn() -> ::std::string::String>)]
    name: Report,
}
