use std::sync::Arc;

macro_rules! store {
    ($name:ident, $item:ident, $row:ty) => {
        #[snapfit::static_dispatch]
        pub trait $name<$item> {
            fn put(&self, item: $item, row: $row);
        }
    };
}

store!(Store, Item, Arc<Ordr>);
