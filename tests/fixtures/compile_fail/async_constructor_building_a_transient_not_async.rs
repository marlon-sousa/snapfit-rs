use snapfit::container;

pub struct Session;

impl Session {
    pub async fn open() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient(build = constructor(open))]
    session: Session,
}
