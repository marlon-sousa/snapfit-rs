use snapfit::container;

pub struct ReportRequest;

pub struct Report;

impl Report {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Desk {
    #[transient(context = std::collections::HashMap<u8, Vec<(a b)>>, fallible = maybe)]
    report: Report,
}
