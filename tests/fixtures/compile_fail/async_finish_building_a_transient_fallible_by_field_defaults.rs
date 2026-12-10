use snapfit::container;

pub struct Receipt;
pub struct ReceiptBuilder;
impl Receipt {
    pub fn builder() -> ReceiptBuilder { ReceiptBuilder }
}
impl ReceiptBuilder {
    pub async fn build(self) -> Result<Receipt, String> { Ok(Receipt) }
}

#[container(field_defaults(fallible = true))]
pub struct Shop {
    #[transient(build = builder)]
    receipt: Receipt,
}
