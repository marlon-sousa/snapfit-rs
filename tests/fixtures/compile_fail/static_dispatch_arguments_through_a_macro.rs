macro_rules! dispatched {
    ($($setting:meta),*) => {
        #[snapfit::static_dispatch($($setting),*)]
        pub trait Database {
            fn source(&self) -> &'static str;
        }
    };
}

dispatched!(
    crate = 3,
    remote = other::Database
);
