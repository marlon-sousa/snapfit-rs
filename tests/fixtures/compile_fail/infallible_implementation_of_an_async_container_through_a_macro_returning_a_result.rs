use std::sync::Arc;
use snapfit::container;

pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
impl RemoteVault {
    pub fn new() -> Result<RemoteVault, std::io::Error> { Ok(RemoteVault) }
}
pub struct Config;
impl Config { pub async fn load() -> Config { Config } }

macro_rules! bank {
    ($implementation:ty) => {
        #[container]
        pub struct Bank {
            #[singleton(async = true, build = constructor(load))]
            config: Arc<Config>,
            #[singleton(implementation = $implementation)]
            vault: Arc<dyn Vault>,
        }
    };
}

bank!(RemoteVault);
