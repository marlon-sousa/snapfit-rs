use snapfit::container;

#[snapfit::static_dispatch]
pub trait Database {
    fn source(&self) -> &'static str;
}

pub struct Postgres;
impl Postgres { pub fn new() -> Self { Self } }
impl Database for Postgres { fn source(&self) -> &'static str { "postgres" } }

pub struct Session;
impl Session { pub fn new(_db: Db) -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }

#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    db: Db,
    #[transient(deps = [db])]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
}
