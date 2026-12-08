use snapfit::container;

#[derive(Clone)]
pub struct Config;

macro_rules! app {
    ($config:ty) => {
        #[container]
        pub struct App {
            #[singleton]
            config: $config,
        }
    };
}

app!(Config);
