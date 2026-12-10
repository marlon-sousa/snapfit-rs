use snapfit::container;

pub struct Receipt;

pub struct ReceiptBuilder;

impl Receipt {
    pub fn builder() -> ReceiptBuilder {
        ReceiptBuilder
    }
}

impl ReceiptBuilder {
    pub async fn build(self) -> Receipt {
        Receipt
    }
}

#[container]
pub struct Shop {
    #[transient(build = builder)]
    receipt: Receipt,
}
