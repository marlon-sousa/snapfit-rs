use snapfit::container;

pub struct Session;

impl Session {
    pub async fn new() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient]
    session: Session,
}
