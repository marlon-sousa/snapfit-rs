use std::sync::Arc;
use snapfit::container;

pub struct ReportRequest;

pub struct Settings;

impl Settings {
    pub fn new() -> Self {
        Self
    }
}

pub struct Report;

#[container]
pub struct Desk {
    #[singleton]
    r#context: Arc<Settings>,

    #[transient(deps = [r#context], context = &ReportRequest, build = factory)]
    report: Report,
}
