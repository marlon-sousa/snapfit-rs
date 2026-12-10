use snapfit::container;

pub struct Quote;
impl Quote { pub async fn new() -> Result<u32, String> { Ok(0) } }
pub struct Stock;
impl Stock { pub async fn new() -> Self { Self } }
pub struct Offer;
impl Offer { pub fn new(_quote: Quote, _stock: Stock) -> Self { Self } }

#[container(concurrent_build = true)]
pub struct Market {
    #[transient(async = true, fallible = true)]
    quote: Quote,
    #[transient(async = true)]
    stock: Stock,
    #[transient(deps = [quote, stock])]
    offer: Offer,
}
