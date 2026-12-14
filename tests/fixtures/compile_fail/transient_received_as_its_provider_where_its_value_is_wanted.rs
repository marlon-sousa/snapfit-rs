use snapfit::container;
#[derive(Clone)] pub struct Request;
pub struct Matcher;
impl Matcher { pub fn new() -> Self { Self } }
pub struct Search;
impl Search { pub fn new(_m: Matcher) -> Self { Self } }
#[container]
pub struct Desk {
    #[transient(context = Request)]
    matcher: Matcher,
    #[transient(deps = [matcher])]
    search: Search,
}
