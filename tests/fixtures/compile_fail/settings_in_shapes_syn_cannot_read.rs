use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config {
    pub fn new() -> Self { Self }
    pub fn open() -> Self { Self }
    pub fn builder() -> Self { Self }
}

#[container(
    crate(snapfit) = snapfit,
    crate = snapfit,
)]
pub struct App {
    #[singleton(
        build = builder{start = open},
        fallible = maybe,
    )]
    config: Arc<Config>,
    #[singleton(build = constructor{open})]
    other: Arc<Config>,
    #[transient(
        context[Config] = std::collections::HashMap<u8, u8>,
        deps[config] = [other],
        fallible = maybe,
        fallible = maybe,
    )]
    report: Config,
}

macro_rules! passed {
    ($($setting:tt)*) => {
        #[container]
        pub struct Passed {
            #[singleton($($setting)*)]
            config: Arc<Config>,
        }
    };
}

passed!(build = builder{start = open}, fallible = maybe);

#[container]
pub struct Others {
    #[singleton(build = default{a = b})]
    config: Arc<Config>,
    #[singleton(build = factory{x})]
    other: Arc<Config>,
    #[singleton(fallible{true} =)]
    third: Arc<Config>,
    #[singleton(leaf_build = constructor{start = open})]
    fourth: Arc<Config>,
    #[singleton(leaf_build = constructor{open})]
    fifth: Arc<Config>,
    #[singleton(deps(a::<b>))]
    sixth: Arc<Config>,
}

#[container(
    crate(snapfit) = snapfit,
    crate(snapfit) = snapfit,
)]
pub struct Copies {
    #[singleton]
    config: Arc<Config>,
}
