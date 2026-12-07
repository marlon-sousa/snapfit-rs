use std::sync::Arc;
use snapfit::container;

pub struct Settings;

impl Settings {
    pub fn new() -> Self {
        Self
    }
}

pub struct ReportRequest;

#[derive(Default)]
pub struct Report;

#[container]
pub struct Desk {
    #[singleton(context = &mut Self)]
    settings: Arc<Settings>,

    #[transient(deps = [settings], context = &'a ReportRequest, build = default)]
    report: Report,
}
