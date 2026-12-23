use snapfit::container;
use std::sync::Arc;

pub struct Report;

impl Report {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient(context = Arc<Requst>)]
    report: Report,
}
