use std::sync::Arc;
use snapfit::container;

pub struct Archive;

impl Archive {
    pub async fn open() -> Result<Self, String> {
        Ok(Self)
    }
}

#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Library {
    #[singleton(fallible = true)]
    archive: Arc<Archive>,
}
