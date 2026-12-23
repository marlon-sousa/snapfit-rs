use snapfit::container;

pub struct Report<'a> {
    pub customer: &'a str,
}
impl Report<'static> {
    pub fn new() -> Self {
        Report { customer: "Ada" }
    }
}

#[container]
pub struct Desk {
    #[transient]
    report: Report<'a>,
}
