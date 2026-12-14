//! Containers whose fields write `Self` in their types: a transient, a
//! singleton its provider holds, a transient a factory receives, and async
//! transients of a concurrent build, each of which a provider's `get` and a
//! factory's inputs must read as the container, as its getter does.

use std::marker::PhantomData;
use std::sync::Arc;

pub struct Tag<T>(PhantomData<T>);

impl<T> Tag<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }

    pub async fn load() -> Self {
        Self(PhantomData)
    }
}

impl<T> Default for Tag<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Tag<T> {
    fn clone(&self) -> Self {
        Self(PhantomData)
    }
}

pub struct Label;

impl Label {
    pub fn new(_tag: Tag<Shop>, _registry: Arc<Tag<Shop>>) -> Self {
        Self
    }

}

pub struct Ticket;

impl Ticket {
    pub fn new(_first: Tag<Market>, _second: Tag<Market>) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[singleton]
    registry: Arc<Tag<Self>>,

    #[transient]
    tag: Tag<Self>,

    #[transient(deps = [tag, registry])]
    label: Label,

    #[transient(deps = [tag, registry], build = factory)]
    made: Label,
}

impl ShopFactories for Shop {
    fn build_made(inputs: ShopMadeInputs) -> Label {
        Label::new(inputs.tag, inputs.registry)
    }
}

#[snapfit::container(concurrent_build = true)]
pub struct Market {
    #[transient(async = true, build = constructor(load))]
    first: Tag<Self>,

    #[transient(async = true, build = constructor(load))]
    second: Tag<Self>,

    #[transient(deps = [first, second])]
    ticket: Ticket,
}

/// Makes each value through its provider.
pub async fn made() -> (Label, Label, Ticket) {
    let shop = Shop::new();
    let label = shop.get_label_provider().get();
    let stamped = shop.get_made_provider().get();
    let ticket = Market::new().get_ticket_provider().get().await;
    (label, stamped, ticket)
}
