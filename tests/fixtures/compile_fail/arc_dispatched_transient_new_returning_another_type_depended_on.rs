use std::sync::Arc;
use snapfit::container;
#[snapfit::static_dispatch]
pub trait Reader {}
pub struct FileReader;
impl Reader for FileReader {}
impl FileReader { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_r: Arc<Readers>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_r: Arc<Readers>, _c: Cart) -> Self { Self } }
#[container]
#[static_dispatch_for(Reader as Readers)]
pub struct Shop {
    #[transient(implementation = FileReader)]
    reader: Arc<Readers>,
    #[transient(deps = [reader])]
    cart: Cart,
    #[transient(deps = [reader, cart])]
    till: Till,
}
