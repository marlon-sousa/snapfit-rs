use snapfit::container;

#[derive(Debug)]
pub struct Closed;
impl std::fmt::Display for Closed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") }
}
impl std::error::Error for Closed {}

pub struct Session;
impl Session {
    pub async fn new() -> Result<Self, Closed> { Ok(Self) }
}

#[container]
pub struct Shop {
    #[transient(fallible = true, error = Closed)]
    session: Session,
}
