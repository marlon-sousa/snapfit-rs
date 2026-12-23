use snapfit::container;

pub struct Request;
pub struct Report;
impl Report {
    pub async fn new() -> Self { Self }
}

#[container]
pub struct Shop {
    #[transient(context = &Request)]
    report: Report,
}
