use snapfit::container;

#[snapfit::static_dispatch]
pub trait Mailer {}

pub struct SmtpMailer;

impl Mailer for SmtpMailer {}

impl SmtpMailer {
    pub async fn new() -> Self {
        Self
    }
}

#[container]
#[static_dispatch_for(Mailer as Mailers)]
pub struct Office {
    #[transient(implementation = SmtpMailer)]
    mailer: Mailers,
}
