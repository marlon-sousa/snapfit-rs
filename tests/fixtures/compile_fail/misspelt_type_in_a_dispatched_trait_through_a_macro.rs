use std::sync::Arc;

macro_rules! database {
    ($name:ident, $row:ty) => {
        #[snapfit::static_dispatch]
        pub trait $name {
            fn put(&self, row: $row);
        }
    };
}

database!(Database, Arc<Ordr>);
