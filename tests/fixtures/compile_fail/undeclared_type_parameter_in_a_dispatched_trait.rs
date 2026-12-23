use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store {
    fn put(&self, item: Arc<T>);
}
