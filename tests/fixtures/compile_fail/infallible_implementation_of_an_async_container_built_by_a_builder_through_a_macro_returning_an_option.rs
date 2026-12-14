use std::sync::Arc;
use snapfit::container;
pub trait Vault: Send + Sync {}
pub struct RemoteVault;
impl Vault for RemoteVault {}
pub struct RemoteVaultBuilder;
impl RemoteVault { pub fn builder() -> RemoteVaultBuilder { RemoteVaultBuilder } }
impl RemoteVaultBuilder { pub fn done(self) -> Option<RemoteVault> { Some(RemoteVault) } }
pub struct Config;
impl Config { pub async fn load() -> Config { Config } }

macro_rules! bank {
    ($finish:ident) => {
        #[container]
        pub struct Bank {
            #[singleton(async = true, build = constructor(load))]
            config: Arc<Config>,
            #[singleton(implementation = RemoteVault, build = builder(finish = $finish))]
            vault: Arc<dyn Vault>,
        }
    };
}
bank!(done);
