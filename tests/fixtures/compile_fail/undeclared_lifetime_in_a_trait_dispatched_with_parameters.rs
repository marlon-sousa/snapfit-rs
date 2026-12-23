use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store<T> {
    fn put(&self, item: T, name: Arc<&'a str>);
}
