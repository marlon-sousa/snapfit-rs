use std::sync::Arc;

macro_rules! store {
    ($name:ident, $row:ty) => {
        #[snapfit::static_dispatch]
        pub trait $name<T> {
            fn put(&self, item: T, row: $row);
        }
    };
}

store!(Store, Arc<Ordr>);
