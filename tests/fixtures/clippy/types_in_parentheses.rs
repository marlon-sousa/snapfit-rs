//! Containers that write types in parentheses wherever snapfit reads one: a
//! field's type, an implementation, a context, an error and an entry of a
//! dispatched type's list, beside the same types written without them, also
//! through a type macro, in a container a `macro_rules!` writes and in one
//! built concurrently.
#![allow(unused_parens)]

use std::fmt;
use std::sync::Arc;
use snapfit::{container, static_dispatch};

#[static_dispatch]
pub trait Reader {
    fn source(&self) -> &'static str;
}

#[derive(Clone)]
pub struct DiskReader;

impl DiskReader {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DiskReader {
    fn default() -> Self {
        Self::new()
    }
}

impl Reader for DiskReader {
    fn source(&self) -> &'static str {
        "disk"
    }
}

#[derive(Default)]
pub struct Config;

pub struct Desk {
    pub sources: [&'static str; 2],
}

impl Desk {
    pub fn new(reader: Arc<dyn Reader>, spare: Arc<dyn Reader>, _config: Arc<Config>) -> Self {
        Self {
            sources: [reader.source(), spare.source()],
        }
    }
}

#[container]
pub struct Library {
    #[singleton(implementation = DiskReader)]
    reader: (Arc<dyn Reader>),
    #[singleton(implementation = (DiskReader))]
    spare: Arc<(dyn Reader + Send + Sync)>,
    #[singleton(build = default)]
    config: ((Arc<Config>)),
    #[singleton(deps = [reader, spare, config])]
    desk: (Arc<(Desk)>),
    #[transient(implementation = DiskReader)]
    fresh: (Arc<dyn Reader>),
}

#[container]
#[static_dispatch_for(Reader as Readers)]
#[extend_static_dispatch(Readers, [(DiskReader)])]
pub struct Archive {
    #[singleton(implementation = (DiskReader))]
    reader: (Arc<Readers>),
    #[singleton(implementation = DiskReader)]
    spare: Arc<(Readers)>,
    #[transient(implementation = DiskReader)]
    fresh: (Readers),
    #[singleton(build = factory, implementations = [(DiskReader), DiskReader])]
    chosen: (Readers),
}

impl ArchiveFactories for Archive {
    fn build_chosen(_inputs: ArchiveChosenInputs) -> Readers {
        Readers::of(DiskReader)
    }
}

pub struct Request {
    pub table: u8,
}

#[derive(Debug)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("the kitchen is closed")
    }
}

impl std::error::Error for Closed {}

pub struct Order {
    pub table: u8,
}

pub struct Meal {
    pub order: Order,
}

impl Meal {
    pub fn cook(order: Order) -> Result<Self, Closed> {
        Ok(Self { order })
    }
}

#[container]
pub struct Kitchen {
    #[transient(context = (&Request), build = factory)]
    order: (Order),
    #[transient(deps = [order], context = &(Request), fallible = true, error = (Closed), build = constructor(cook))]
    meal: (Meal),
}

impl KitchenFactories for Kitchen {
    fn build_order(inputs: KitchenOrderInputs<'_>) -> Order {
        Order {
            table: inputs.context.table,
        }
    }
}

macro_rules! config_type {
    () => {
        Config
    };
}

#[derive(Default)]
pub struct Till<T> {
    pub float: T,
}

impl<T: Default> Till<T> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<T> Reader for Till<T> {
    fn source(&self) -> &'static str {
        "till"
    }
}

pub struct Clock;

impl Clock {
    pub async fn new(_config: Arc<Config>, _till: Arc<Till<u8>>) -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Shop {
    #[singleton(build = default)]
    config: (Arc<(Config)>),
    #[singleton(build = default)]
    written_by_a_macro: (Arc<config_type!()>),
    #[singleton(build = default)]
    macro_in_parentheses: Arc<(config_type!())>,
    #[singleton]
    till: Arc<(Till<(u8)>)>,
    #[singleton(deps = [config, till], async = true)]
    clock: (Arc<Clock>),
    #[transient(build = factory)]
    ranking: (impl Copy),
}

impl ShopFactories for Shop {
    fn build_ranking(_inputs: ShopRankingInputs) -> impl Copy {
        1_u32
    }
}

macro_rules! market {
    ($readers:ty, $implementation:ty, $context:ty) => {
        #[container]
        #[static_dispatch_for(Reader as Tills)]
        pub struct Market {
            #[singleton(implementation = $implementation)]
            passed: $readers,
            #[singleton(implementation = Till<u8>)]
            written: Arc<Tills>,
            #[transient(context = $context, build = factory)]
            order: Order,
            #[transient(deps = [order], context = &Request)]
            stall: Stall,
        }
    };
}

pub struct Stall {
    pub order: Order,
}

impl Stall {
    pub fn new(order: Order) -> Self {
        Self { order }
    }
}

market!((Arc<(Tills)>), (self::Till<(u8)>), (&'_ (Request)));

impl MarketFactories for Market {
    fn build_order(inputs: MarketOrderInputs<'_>) -> Order {
        Order {
            table: inputs.context.table,
        }
    }
}

#[container]
#[static_dispatch_for(Reader as Boxes)]
pub struct Bounds {
    #[singleton(implementation = Till<Option<Box<dyn (Reader)>>>)]
    boxed: Arc<Boxes>,
    #[singleton(implementation = Till<Option<Box<dyn Reader>>>)]
    also_boxed: Arc<Boxes>,
    #[transient(context = (&'_ ((dyn (Reader) + Sync))), build = factory)]
    order: Order,
    #[transient(deps = [order], context = &(dyn Reader + Sync))]
    stall: Stall,
}

impl BoundsFactories for Bounds {
    fn build_order(_inputs: BoundsOrderInputs<'_>) -> Order {
        Order { table: 0 }
    }
}
