use snapfit::container;

pub struct Receipt;
impl Receipt {
    pub fn new() -> Result<Receipt, std::io::Error> { Ok(Receipt) }
}

#[container]
pub struct Shop {
    #[transient(context = u32)]
    receipt: Receipt,
}
