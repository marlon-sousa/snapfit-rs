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
    #[transient(context = 3)]
    report: Report,
}
