use snapfit::container;
pub struct Request;
pub struct Report<'a> { pub name: &'a str }
impl Report<'_> { pub fn new() -> Self { Self { name: "Ada" } } }
pub struct Summary<'a> { pub report: Report<'a> }
impl<'a> Summary<'a> { pub fn new(report: Report<'a>) -> Self { Self { report } } }
#[container]
pub struct Desk {
    #[transient(context = &Request)]
    report: Report<'static>,
    #[transient(context = &Request, deps = [report])]
    summary: Summary<'static>,
    #[transient(context = Request, deps = [report])]
    owned: Summary<'static>,
}
