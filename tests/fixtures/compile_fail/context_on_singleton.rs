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
    #[singleton(context = &ReportRequest)]
    report: Report,
}
