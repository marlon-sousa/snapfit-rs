//! An async singleton of a container built concurrently lists an async
//! transient, so it receives the transient's provider, but its `new` takes
//! the transient's own type.

use std::sync::Arc;

pub struct Bell;

impl Bell {
    pub async fn new() -> Self {
        Self
    }
}

pub struct Rack;

impl Rack {
    pub async fn new(_bell: Bell) -> Self {
        Self
    }
}

#[snapfit::container(concurrent_build = true)]
pub struct Shop {
    #[transient(async = true)]
    bell: Bell,

    #[singleton(deps = [bell], async = true)]
    rack: Arc<Rack>,
}

fn main() {}
