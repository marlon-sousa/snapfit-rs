use snapfit::container;
#[derive(Clone)] pub struct Request;
pub struct Matcher;
impl Matcher { pub fn new() -> u32 { 1 } }
pub struct Search;
impl Search { pub fn new(_a: Matcher) -> Self { Self } }
pub struct Page;
impl Page { pub fn new(_a: Matcher, _s: Search) -> Self { Self } }
pub struct Filter;
impl Filter { pub fn new() -> u64 { 1 } }
pub struct Report;
impl Report { pub fn new(_a: Filter) -> Self { Self } }
pub struct Sheet;
impl Sheet { pub fn new(_a: Filter, _r: Report) -> Self { Self } }
#[container]
pub struct Desk {
    #[transient(context = Request)]
    matcher: Matcher,
    #[transient(context = Request, deps = [matcher])]
    search: Search,
    #[transient(context = Request, deps = [matcher, search])]
    page: Page,
    #[transient(context = &Request)]
    filter: Filter,
    #[transient(context = &Request, deps = [filter])]
    report: Report,
    #[transient(context = &Request, deps = [filter, report])]
    sheet: Sheet,
}
