use snapfit::container;
use std::sync::Arc;

macro_rules! shop {
    ($name:ident, $config:ty) => {
        #[container]
        pub struct $name {
            #[singleton]
            config: $config,
        }
    };
}

shop!(Shop, Arc<Confg>);
