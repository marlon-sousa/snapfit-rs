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

pub trait Vault {}

pub struct RemoteVault;

impl Vault for RemoteVault {}

impl RemoteVault {
    pub fn new() -> Self {
        Self
    }
}

pub struct Clock;

impl Clock {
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

#[container]
#[static_dispatch_for(Mailer as Mailers)]
pub struct Office {
    #[singleton(implementation = SmtpMailer)]
    mailer: Mailers,
    #[transient(implementation = SmtpMailer)]
    courier: Mailers,
    #[singleton(fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[singleton]
    clock: Arc<Clock>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}
