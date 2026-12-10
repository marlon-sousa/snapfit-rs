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

#[container]
#[static_dispatch_for(Mailer as Mailers)]
pub struct Office {
    #[singleton(implementation = SmtpMailer)]
    mailer: Mailers,
}
