//! A transient with no context lists a transient that has one, so it
//! receives that transient's provider, but its `new` takes the transient's
//! own type.

pub struct Visitor;

pub struct Greeting;

impl Greeting {
    pub fn new() -> Self {
        Self
    }
}

pub struct Bellhop;

impl Bellhop {
    pub fn new(_greeting: Greeting) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Desk {
    #[transient(context = Visitor)]
    greeting: Greeting,

    #[transient(deps = [greeting])]
    bellhop: Bellhop,
}

fn main() {}
