use snapfit::container;

use std::fmt::Display;

#[container]
pub struct Shop {
    #[transient(async = true, build = factory)]
    greeting: impl Display,
}
