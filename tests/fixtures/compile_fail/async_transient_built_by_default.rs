use snapfit::container;

#[derive(Default)]
pub struct Session;

#[derive(Default)]
pub struct Ticket;

#[container]
pub struct Shop {
    #[transient(async = true, build = default)]
    session: Session,
    #[transient(async = true, fallible = true, build = default)]
    ticket: Ticket,
}
