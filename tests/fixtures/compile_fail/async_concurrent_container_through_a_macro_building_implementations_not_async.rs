use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Mailer {}

#[derive(Clone)]
pub struct SmtpMailer;

impl Mailer for SmtpMailer {}

impl SmtpMailer {
    pub async fn new() -> Self {
        Self
    }
}

pub trait Vault: Send + Sync {}

pub struct AsyncVault;

impl Vault for AsyncVault {}

impl AsyncVault {
    pub async fn new() -> Self {
        Self
    }
}

pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

macro_rules! office {
    ($vault:ty, $mailer:ident) => {
        #[container(concurrent_build = true)]
        #[static_dispatch_for(Mailer as Mailers)]
        pub struct Office {
            #[singleton(implementation = $vault)]
            vault: Arc<dyn Vault>,
            #[singleton(implementation = $mailer)]
            mailer: Mailers,
            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,
        }
    };
}

office!(AsyncVault, SmtpMailer);
