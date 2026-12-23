use std::fmt::Display;
use snapfit::container;
macro_rules! shown { () => { impl Display }; }
pub fn make() -> impl Display { 1_u32 }
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    greeting: shown!(),
}
