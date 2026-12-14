use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Mailer {}

#[derive(Clone)]
pub struct SmtpMailer;

impl Mailer for SmtpMailer {}

impl SmtpMailer {
    pub async fn new(_session: Session) -> Self {
        Self
    }
}

pub trait Vault: Send + Sync {}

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

pub struct Session;

impl Session {
    pub async fn new() -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
#[static_dispatch_for(Mailer as Mailers)]
pub struct Office {
    #[singleton]
    clock: Arc<Clock>,
    #[singleton(fallible = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
    #[transient(async = true)]
    session: Session,
    #[transient(deps = [session], implementation = SmtpMailer)]
    courier: Mailers,
}
