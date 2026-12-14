//! Containers whose fields write `Self` in their types, each of which the
//! code snapfit writes outside the container's `impl` must read as the
//! container, as its getter does: a provider's `get`, the singletons it
//! holds and the chain it builds, a factory's inputs and the factories
//! trait, a dispatched type's alias and its checks, from an implementation,
//! an `extend_static_dispatch` entry or a trait's arguments, a `Self` passed
//! to a type macro, a projection, a function pointer, a closure a provider
//! holds, the transients of async, fallible and concurrent builds, deprecated
//! containers, and a container a `macro_rules!` writes, passing `Self` as a
//! type, an identifier, a path or a token. A `Self` in an item of its own,
//! written in a const block, still names that item, however its generics
//! and `where` clause are written.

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

/// A type whose const argument is a block.
#[derive(Default)]
pub struct Counted<const N: usize>;

macro_rules! tag_of {
    ($owner:ty) => {
        Tag<$owner>
    };
}

/// A module whose name is a contextual keyword.
pub mod union {
    pub struct Tag<T>(std::marker::PhantomData<T>);

    impl<T> Tag<T> {
        pub fn new() -> Self {
            Self(std::marker::PhantomData)
        }
    }

    impl<T> Default for Tag<T> {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub struct Unioned;

impl Unioned {
    pub fn new(_tag: union::Tag<Shop>) -> Self {
        Self
    }
}

pub trait Named {
    type Tag;
}

impl Named for Shop {
    type Tag = Tag<Shop>;
}

pub struct Judged;

impl Judged {
    pub fn new(_judge: Arc<dyn Fn(&Shop) -> u8 + Send + Sync>) -> Self {
        Self
    }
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

    #[transient(build = default)]
    generic: Counted<{
        struct Pair<A, B>(A, B);
        impl<A, B> Pair<A, B> {
            fn me(self) -> Self {
                self
            }
        }
        let _ = Pair::<u8, u8>::me;
        3
    }>,

    #[transient(build = default)]
    bounded: Counted<{
        struct Wall;
        impl Wall
        where
            Wall: Sized,
        {
            const fn new() -> Self {
                Wall
            }
        }
        let _ = Wall::new();
        4
    }>,

    #[transient]
    through_union: union::Tag<Self>,

    #[transient(deps = [through_union])]
    unioned: Unioned,

    #[transient]
    projected: <Self as Named>::Tag,

    #[transient(build = factory)]
    pointer: fn(&Self) -> u8,

    #[singleton(build = factory)]
    judge: Arc<dyn Fn(&Self) -> u8 + Send + Sync>,

    #[transient(deps = [judge])]
    judged: Judged,

    #[transient(deps = [tag, registry])]
    label: Label,

    #[transient(deps = [tag, registry], build = factory)]
    made: Label,

    #[transient(build = factory)]
    stamp: Tag<Self>,

    #[singleton(build = factory)]
    union_kept: Arc<union::Tag<Self>>,

    #[transient(build = factory)]
    converted: impl Into<Tag<Self>>,

    #[transient(async = true, build = factory)]
    awaited: impl Into<Tag<Self>>,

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

    fn build_pointer(_inputs: ShopPointerInputs) -> fn(&Self) -> u8 {
        |_| 1
    }

    fn build_judge(_inputs: ShopJudgeInputs) -> Arc<dyn Fn(&Self) -> u8 + Send + Sync> {
        Arc::new(|_| 2)
    }

    fn build_stamp(_inputs: ShopStampInputs) -> Tag<Self> {
        Tag::new()
    }

    fn build_union_kept(_inputs: ShopUnionKeptInputs) -> Arc<union::Tag<Self>> {
        Arc::new(union::Tag::new())
    }

    fn build_converted(_inputs: ShopConvertedInputs) -> impl Into<Tag<Self>> {
        Tag::new()
    }

    async fn build_awaited(_inputs: ShopAwaitedInputs) -> impl Into<Tag<Self>> {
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

/// A dispatched trait whose argument the container names as `Self`.
#[snapfit::static_dispatch]
pub trait Keeper<T> {
    fn kept(&self) -> Option<T>;
}

impl<T, U> Keeper<T> for Pg<U> {
    fn kept(&self) -> Option<T> {
        None
    }
}

#[snapfit::container]
#[static_dispatch_for(Store as Stores)]
#[static_dispatch_for(Keeper<Self> as Keepers)]
#[static_dispatch_for(Keeper<<Self as Named>::Tag> as ProjectedKeepers)]
#[static_dispatch_for(Keeper<fn(&Self) -> Self> as PointerKeepers)]
#[extend_static_dispatch(Stores, [My<Self>])]
pub struct Depot {
    #[singleton(implementation = Pg<Self>, build = default)]
    store: Arc<Stores>,

    #[transient(implementation = Pg<Self>, build = default)]
    fresh: Stores,

    #[singleton(implementation = Pg<Self>, build = default)]
    keeper: Arc<Keepers>,

    #[singleton(implementation = Pg<Self>, build = default)]
    projected_keeper: Arc<ProjectedKeepers>,

    #[singleton(implementation = Pg<Self>, build = default)]
    pointer_keeper: Arc<PointerKeepers>,
}

impl Named for Depot {
    type Tag = u16;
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

#[derive(Default)]
pub struct My<T>(PhantomData<T>);

impl<T> Store for My<T> {
    fn name(&self) -> &'static str {
        "my"
    }
}

/// A deprecated container, whose `Self` names it through its hidden alias,
/// so that nothing snapfit writes warns.
pub mod retired {
    #![deny(deprecated)]

    use super::*;

    #[deprecated]
    #[snapfit::container]
    #[static_dispatch_for(Store as Shelves)]
    #[static_dispatch_for(Keeper<Self> as Keepers)]
    pub struct Archive {
        #[singleton(implementation = Pg<Self>, build = default)]
        keeper: Arc<Keepers>,

        #[transient(build = factory, implementations = [Pg<Self>, Pg<u8>])]
        fresh_keeper: Keepers,

        #[singleton(implementation = Pg<Self>, build = default)]
        store: Arc<Shelves>,

        #[singleton(build = factory, implementations = [Pg<Self>, My<Self>])]
        chosen: Arc<Shelves>,

        #[singleton(build = factory)]
        kept: Arc<Tag<Self>>,

        #[transient]
        tag: Tag<Self>,

        #[transient(deps = [tag])]
        stub: Filed,
    }

    pub struct Filed;

    #[allow(deprecated)]
    impl Filed {
        pub fn new(_tag: Tag<Archive>) -> Self {
            Self
        }
    }

    #[allow(deprecated)]
    impl ArchiveFactories for Archive {
        fn build_chosen(_inputs: ArchiveChosenInputs) -> Arc<Shelves> {
            Arc::new(Shelves::of(My::default()))
        }

        fn build_fresh_keeper(_inputs: ArchiveFreshKeeperInputs) -> Keepers {
            Keepers::of(Pg::<u8>::default())
        }

        fn build_kept(_inputs: ArchiveKeptInputs) -> Arc<Tag<Self>> {
            Arc::new(Tag::new())
        }
    }
}

/// A container deprecated through `cfg_attr`, whose trait argument names
/// it through its hidden alias.
pub mod shelved {
    #![deny(deprecated)]

    use super::*;

    #[cfg_attr(all(), deprecated = "old")]
    #[snapfit::container]
    #[static_dispatch_for(Keeper<Self> as Keepers)]
    pub struct Cellar {
        #[singleton(implementation = Pg<Self>, build = default)]
        keeper: Arc<Keepers>,
    }
}

/// A container a `macro_rules!` writes, passing `Self` as a type, an
/// identifier, a path and a token.
macro_rules! warehouse {
    (
        $kept:ty,
        $tag:ty,
        $implementation:ty,
        $owner:ident,
        $path:path,
        $token:tt,
        $path_trait:path
    ) => {
        #[snapfit::container]
        #[static_dispatch_for(Store as Bins)]
        #[static_dispatch_for(Keeper<$implementation> as TypedKeepers)]
        #[static_dispatch_for(Keeper<$owner> as NamedKeepers)]
        #[static_dispatch_for(Keeper<$token> as TokenKeepers)]
        #[static_dispatch_for($path_trait as PathKeepers)]
        pub struct Warehouse {
            #[singleton(implementation = Pg<Self>, build = default)]
            typed_keeper: Arc<TypedKeepers>,

            #[singleton(implementation = Pg<Self>, build = default)]
            named_keeper: Arc<NamedKeepers>,

            #[singleton(implementation = Pg<Self>, build = default)]
            token_keeper: Arc<TokenKeepers>,

            #[singleton(implementation = Pg<Self>, build = default)]
            path_keeper: Arc<PathKeepers>,

            #[singleton(build = factory)]
            kept: $kept,

            #[transient]
            tag: $tag,

            #[transient(deps = [tag])]
            crate_: Crate,

            #[transient]
            by_ident: Tag<$owner>,

            #[transient]
            by_path: $path,

            #[transient]
            by_token: Tag<$token>,

            #[transient(deps = [by_ident, by_path, by_token])]
            sorted: Sorted,

            #[singleton(implementation = $implementation, build = default)]
            bin: Arc<Bins>,
        }
    };
}

pub struct Crate;

impl Crate {
    pub fn new(_tag: Tag<Warehouse>) -> Self {
        Self
    }
}

pub struct Sorted;

impl Sorted {
    pub fn new(_ident: Tag<Warehouse>, _path: Tag<Warehouse>, _token: Tag<Warehouse>) -> Self {
        Self
    }
}

warehouse!(
    Arc<Tag<Self>>,
    Tag<Self>,
    Pg<Self>,
    Self,
    Tag<Self>,
    Self,
    Keeper<Self>
);

impl WarehouseFactories for Warehouse {
    fn build_kept(_inputs: WarehouseKeptInputs) -> Arc<Tag<Self>> {
        Arc::new(Tag::new())
    }
}

/// Makes each value through its provider.
pub async fn made() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let shop = Shop::new();
    let _ = shop.get_label_provider().get();
    let _ = shop.get_made_provider().get();
    let _ = shop.get_stamp_provider().get();
    let _ = shop.get_passed_provider().get();
    let _ = shop.get_counted_provider().get();
    let _ = (shop.get_generic_provider().get(), shop.get_bounded_provider().get());
    let _ = shop.get_unioned_provider().get();
    let _: Tag<Shop> = shop.get_converted_provider().get().into();
    let _: Tag<Shop> = shop.get_awaited_provider().get().await.into();
    let _ = shop.get_union_kept();
    let _: Tag<Shop> = shop.get_projected_provider().get();
    let _ = (shop.get_pointer_provider().get())(&shop);
    let _ = shop.get_judged_provider().get();
    let _ = shop.get_pair_provider().get()?;
    let _ = shop.get_kept();
    let _ = shop.get_printer();
    let depot = Depot::new();
    let _ = (depot.get_store().name(), depot.get_fresh_provider().get().name());
    let _: Option<Depot> = depot.get_keeper().kept();
    let _: Option<u16> = depot.get_projected_keeper().kept();
    let _: Option<fn(&Depot) -> Depot> = depot.get_pointer_keeper().kept();
    let market = Market::new();
    let _ = market.get_ticket_provider().get().await;
    let _ = market.get_receipt_provider().get().await?;
    let _ = Stall::new().get_stub_provider().get().await;
    let warehouse = Warehouse::new();
    let _ = (warehouse.get_crate__provider().get(), warehouse.get_bin().name());
    let _ = warehouse.get_sorted_provider().get();
    let _: Option<Pg<Warehouse>> = warehouse.get_typed_keeper().kept();
    let _: Option<Warehouse> = warehouse.get_named_keeper().kept();
    let _: Option<Warehouse> = warehouse.get_token_keeper().kept();
    let _: Option<Warehouse> = warehouse.get_path_keeper().kept();
    Ok(())
}
