use snapfit::container;
pub struct Receipt;
pub struct ReceiptBuilder;
impl Receipt { pub fn builder() -> ReceiptBuilder { ReceiptBuilder } }
impl ReceiptBuilder { pub async fn build(self) -> Receipt { Receipt } }
pub struct Bag;
impl Bag { pub fn new(_b: Receipt) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(build = builder)]
    receipt: Receipt,
    #[transient(deps = [receipt])]
    bag: Bag,
}
