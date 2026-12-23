use std::sync::Arc;

macro_rules! row {
    () => {
        Arc<Ordr>
    };
}

#[snapfit::static_dispatch]
pub trait Store {
    fn put(&self, row: row!());
}
