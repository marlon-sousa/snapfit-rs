use std::sync::Arc;

pub const LENGTH: usize = 4;

#[snapfit::static_dispatch]
pub trait Buffer {
    fn fill(&self, bytes: Arc<[u8; LENGHT]>);
}
