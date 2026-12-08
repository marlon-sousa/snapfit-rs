use snapfit::container;

pub struct ReportRequest;
macro_rules! request_type { () => { ReportRequest }; }
pub struct Report;

impl Report {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Desk {
    #[transient(context = &Vec<request_type!()>)]
    report: Report,
}
