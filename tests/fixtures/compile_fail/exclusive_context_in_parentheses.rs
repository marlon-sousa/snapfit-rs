use snapfit::container;

pub struct Address;

pub struct Report;

impl Report {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Desk {
    #[transient(context = (&mut Address))]
    report: Report,
}
