use std::sync::Arc;

macro_rules! store {
    ($item:ident, $row:ty, $name:ident) => {
        #[snapfit::static_dispatch]
        pub trait $name<$item> {
            fn put(&self, item: $item, row: $row);
        }
    };
}

store!(Item, Arc<Ordr>, Store);
