use std::sync::Arc;
use snapfit::container;

pub struct Archive;

impl Archive {
    pub fn open() -> Self {
        Self
    }
}

#[container(leaf_build = constructor(open))]
pub struct Library {
    #[singleton]
    archive: Arc<Archive>,
}
