use snapfit::container;
pub struct Matcher;
impl Matcher { pub fn new() -> Self { Self } }
pub struct Index;
impl Index { pub fn new() -> Self { Self } }
pub struct Search;
impl Search { pub fn new(_r: u8, _a: Matcher, _b: Index) -> Self { Self } }
#[container]
pub struct Desk {
    #[transient]
    matcher: Matcher,
    #[transient]
    index: Index,
    #[transient(deps = [matcher, index])]
    search: Search,
}
