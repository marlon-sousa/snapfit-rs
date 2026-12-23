use std::fmt::Debug;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    count: impl Into<impl Debug>,
}

impl DeskFactories for Desk {
    fn build_count(_inputs: DeskCountInputs<'_>) -> u8 {
        1
    }
}
