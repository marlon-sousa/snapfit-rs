use std::sync::Arc;

macro_rules! row {
    () => {
        Arc<Ordr>
    };
}

#[snapfit::static_dispatch]
pub trait Store<T> {
    fn put(&self, item: T, row: row!());
}
