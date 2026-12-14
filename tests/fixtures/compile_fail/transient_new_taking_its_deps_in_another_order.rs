use snapfit::container;
pub struct Matcher;
impl Matcher { pub fn new() -> Self { Self } }
pub struct Index;
impl Index { pub fn new() -> Self { Self } }
pub struct Search;
impl Search { pub fn new(_b: Index, _a: Matcher) -> Self { Self } }
pub struct Page;
impl Page { pub fn new(_s: Search) -> Self { Self } }
#[container]
pub struct Desk {
    #[transient]
    matcher: Matcher,
    #[transient]
    index: Index,
    #[transient(deps = [matcher, index])]
    search: Search,
    #[transient(deps = [search])]
    page: Page,
}
