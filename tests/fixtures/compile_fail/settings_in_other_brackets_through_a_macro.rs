use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[snapfit::static_dispatch]
pub trait Database {
    fn name(&self) -> &'static str;
}

pub struct Postgres;
impl Postgres { pub fn new() -> Self { Self } }
impl Database for Postgres {
    fn name(&self) -> &'static str { "postgres" }
}

macro_rules! app {
    ($singleton:tt; $setting:meta; $dispatch:tt) => {
        #[container]
        #[static_dispatch_for $dispatch]
        pub struct App {
            #[singleton $singleton]
            config: Arc<Config>,
            #[singleton($setting)]
            cache: Arc<Config>,
            #[singleton]
            db: Arc<Postgres>,
        }
    };
}

app!([build = default]; deps{config}; {Database as Db});

macro_rules! other {
    ($singleton:meta; $dispatch:meta) => {
        #[container]
        #[$dispatch]
        pub struct Other {
            #[$singleton]
            config: Arc<Config>,
            #[singleton]
            db: Arc<Postgres>,
        }
    };
}

other!(singleton[build = default]; static_dispatch_for[Database as Ob]);
