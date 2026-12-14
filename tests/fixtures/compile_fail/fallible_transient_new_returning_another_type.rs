use snapfit::container;
#[derive(Debug)]
pub struct Closed;
impl std::fmt::Display for Closed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") }
}
impl std::error::Error for Closed {}
pub struct Session;
impl Session { pub fn new() -> Result<u32, Closed> { Ok(1) } }
#[container]
pub struct Shop {
    #[transient(fallible = true)]
    session: Session,
}
