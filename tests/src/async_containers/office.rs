//! An async container whose singletons are built by an awaited `new`, an
//! awaited implementation of a trait object, and an awaited implementation
//! of a trait it dispatches statically, beside one built at once.

use std::sync::Arc;

use snapfit::container;

pub struct Clock {
    pub zone: &'static str,
}

impl Clock {
    pub async fn new() -> Self {
        Self { zone: "UTC" }
    }
}

pub trait Vault: Send + Sync {
    fn kind(&self) -> &'static str;
}

pub struct RemoteVault;

impl RemoteVault {
    pub async fn new() -> Self {
        Self
    }
}

impl Vault for RemoteVault {
    fn kind(&self) -> &'static str {
        "remote"
    }
}

#[snapfit::static_dispatch]
pub trait Mailer {
    fn via(&self) -> &'static str;
}

#[derive(Clone)]
pub struct SmtpMailer;

impl SmtpMailer {
    pub async fn new() -> Self {
        Self
    }
}

impl Mailer for SmtpMailer {
    fn via(&self) -> &'static str {
        "smtp"
    }
}

#[derive(Clone)]
pub struct LogMailer;

impl LogMailer {
    pub fn new() -> Self {
        Self
    }
}

impl Mailer for LogMailer {
    fn via(&self) -> &'static str {
        "log"
    }
}

#[container]
#[static_dispatch_for(Mailer as Mailers)]
pub struct OfficeContainer {
    #[singleton(async = true)]
    clock: Arc<Clock>,

    #[singleton(async = true, implementation = RemoteVault)]
    vault: Arc<dyn Vault>,

    #[singleton(async = true, implementation = SmtpMailer)]
    mailer: Mailers,

    #[singleton(implementation = LogMailer)]
    journal: Arc<Mailers>,
}
