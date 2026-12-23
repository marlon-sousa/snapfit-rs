use std::fmt::Display;
use std::sync::Arc;
use snapfit::container;
pub struct Card;
impl Card {
    pub async fn new(_greeting: Arc<impl Display>) -> Self {
        Self
    }
}
#[container]
pub struct Shop {
    #[transient]
    greeting: Arc<impl Display>,
    #[transient(async = true, deps = [greeting])]
    card: Card,
}
