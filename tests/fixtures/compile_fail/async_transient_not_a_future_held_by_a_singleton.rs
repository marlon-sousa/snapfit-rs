//! An async transient built by no future that only a singleton lists, so
//! that only its getter and its provider build it: one error, at its async.
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Desk;
impl Desk { pub fn new(_sessions: ShopSessionProvider) -> Self { Self } }
impl Clone for Desk { fn clone(&self) -> Self { Self } }
#[snapfit::container]
pub struct Shop {
    #[transient(async = true)]
    session: Session,
    #[singleton(deps = [session])]
    desk: Desk,
}
