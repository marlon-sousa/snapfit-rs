use snapfit::container;
use std::sync::Arc;

const LENGTH: usize = 4;

#[container]
pub struct Shop {
    #[singleton(build = default)]
    shelves: Arc<[u8; LENGHT]>,
}
