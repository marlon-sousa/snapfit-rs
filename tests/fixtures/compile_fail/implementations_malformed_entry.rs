use std::sync::Arc;
use snapfit::container;

pub trait Reader {
    fn source(&self) -> &'static str;
}

pub struct DiskReader;

impl DiskReader {
    pub fn new() -> Self {
        Self
    }
}

impl Reader for DiskReader {
    fn source(&self) -> &'static str {
        "disk"
    }
}

#[container]
pub struct Desk {
    #[singleton(build = factory, implementations = [DiskReader, (a b)], fallible = maybe)]
    reader: Arc<dyn Reader>,
}
