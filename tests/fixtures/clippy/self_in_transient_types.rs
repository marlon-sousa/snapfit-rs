//! Containers whose fields write `Self` in their types, each of which the
//! code snapfit writes outside the container's `impl` must read as the
//! container, as its getter does: a provider's `get`, the singletons it
//! holds and the chain it builds, a factory's inputs and the factories
//! trait, a dispatched type's alias, a `Self` passed to a type macro, and
//! the transients of async, fallible and concurrent builds. A `Self` in an
//! item of its own, written in a const block, still names that item.

use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

pub struct Tag<T>(PhantomData<T>);

impl<T> Tag<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }

    pub fn checked() -> Result<Self, TagError> {
        Ok(Self::new())
    }

    pub async fn load() -> Self {
        Self::new()
    }

    pub async fn try_load() -> Result<Self, TagError> {
        Ok(Self::new())
    }
}

impl<T> Default for Tag<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub struct TagError;

impl fmt::Display for TagError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("no tag")
    }
}

impl std::error::Error for TagError {}

/// A type a const block names, whose own `impl` writes `Self`.
#[derive(Default)]
pub struct Counted<const N: usize>;

macro_rules! tag_of {
    ($owner:ty) => {
        Tag<$owner>
    };
}

pub struct Label;

impl Label {
    pub fn new(_tag: Tag<Shop>, _registry: Arc<Tag<Shop>>) -> Self {
        Self
    }
}

pub struct Pair;

impl Pair {
    pub fn new(_boxed: Tag<Shop>, _typed: Tag<Shop>) -> Self {
        Self
    }
}

#[derive(Clone)]
pub struct Printer;

impl Printer {
    pub fn new(_tags: ShopTagProvider) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[singleton]
    registry: Arc<Tag<Self>>,

    #[singleton(build = factory)]
    kept: Arc<Tag<Self>>,

    #[singleton(deps = [tag])]
    printer: Printer,

    #[transient]
    tag: Tag<Self>,

    #[transient]
    passed: tag_of!(Self),

    #[transient(build = default)]
    counted: Counted<{
        struct Size;
        impl Size {
            const fn new() -> Self {
                Size
            }
            const fn of(self) -> usize {
                2
            }
        }
        Size::new().of()
    }>,

    #[transient(deps = [tag, registry])]
    label: Label,

    #[transient(deps = [tag, registry], build = factory)]
    made: Label,

    #[transient(build = factory)]
    stamp: Tag<Self>,

    #[transient(fallible = true, build = constructor(checked))]
    boxed: Tag<Self>,

    #[transient(fallible = true, error = TagError, build = constructor(checked))]
    typed: Tag<Self>,

    #[transient(deps = [boxed, typed])]
    pair: Pair,
}

impl ShopFactories for Shop {
    fn build_kept(_inputs: ShopKeptInputs) -> Arc<Tag<Self>> {
        Arc::new(Tag::new())
    }

    fn build_made(inputs: ShopMadeInputs) -> Label {
        Label::new(inputs.tag, inputs.registry)
    }

    fn build_stamp(_inputs: ShopStampInputs) -> Tag<Self> {
        Tag::new()
    }
}

#[snapfit::static_dispatch]
pub trait Store {
    fn name(&self) -> &'static str;
}

pub struct Pg<T>(PhantomData<T>);

impl<T> Default for Pg<T> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<T> Store for Pg<T> {
    fn name(&self) -> &'static str {
        "pg"
    }
}

#[snapfit::container]
#[static_dispatch_for(Store as Stores)]
pub struct Depot {
    #[singleton(implementation = Pg<Self>, build = default)]
    store: Arc<Stores>,

    #[transient(implementation = Pg<Self>, build = default)]
    fresh: Stores,
}

pub struct Ticket;

impl Ticket {
    pub fn new(_first: Tag<Market>, _second: Tag<Market>) -> Self {
        Self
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

    #[transient(async = true, fallible = true, build = constructor(try_load))]
    boxed: Tag<Self>,

    #[transient(async = true, fallible = true, error = TagError, build = constructor(try_load))]
    typed: Tag<Self>,

    #[transient(deps = [boxed, typed])]
    receipt: Ticket,
}

pub struct Stub;

impl Stub {
    pub fn new(_tag: Tag<Stall>) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Stall {
    #[transient(async = true, build = constructor(load))]
    tag: Tag<Self>,

    #[transient(deps = [tag])]
    stub: Stub,
}

/// Makes each value through its provider.
pub async fn made() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let shop = Shop::new();
    let _ = shop.get_label_provider().get();
    let _ = shop.get_made_provider().get();
    let _ = shop.get_stamp_provider().get();
    let _ = shop.get_passed_provider().get();
    let _ = shop.get_counted_provider().get();
    let _ = shop.get_pair_provider().get()?;
    let _ = shop.get_kept();
    let _ = shop.get_printer();
    let depot = Depot::new();
    let _ = (depot.get_store().name(), depot.get_fresh_provider().get().name());
    let market = Market::new();
    let _ = market.get_ticket_provider().get().await;
    let _ = market.get_receipt_provider().get().await?;
    let _ = Stall::new().get_stub_provider().get().await;
    Ok(())
}
