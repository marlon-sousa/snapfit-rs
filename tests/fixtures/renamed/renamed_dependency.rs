//! A crate that depends on snapfit only under the name di: a dispatched
//! trait and its supertrait, a container with a fallible field, a factory,
//! fields of the dispatched type and a transient one, transients that take a
//! context and can fail, one naming its error and one not, and a singleton
//! holding a transient's provider, all written with `crate = di`, and a
//! container built concurrently whose singletons can fail.

use std::sync::Arc;

#[di::static_dispatch(crate = di)]
pub trait Named {
    fn name(&self) -> String;
}

#[di::static_dispatch(crate = di)]
pub trait Ledger: Named {
    fn balance(&self) -> u32;
}

#[derive(Default, Clone)]
pub struct Postgres;

impl Named for Postgres {
    fn name(&self) -> String {
        "postgres".to_owned()
    }
}

impl Ledger for Postgres {
    fn balance(&self) -> u32 {
        7
    }
}

#[derive(Default, Clone)]
pub struct Memory;

impl Named for Memory {
    fn name(&self) -> String {
        "memory".to_owned()
    }
}

impl Ledger for Memory {
    fn balance(&self) -> u32 {
        0
    }
}

/// A loaded setting, whose constructor can fail.
#[derive(Clone)]
pub struct Loaded;

impl Loaded {
    /// Loads the setting.
    pub fn load() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

/// The request a ticket is opened for.
pub struct Request;

/// A ticket, opened by a factory for a request.
pub struct Opened;

/// A ticket fetched once it is open.
pub struct Fetched;

impl Fetched {
    /// Fetches the opened ticket.
    pub fn fetch(_opened: Opened) -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

/// A desk, which opens tickets through their provider.
pub struct Desk {
    opened: ShopOpenedProvider,
}

impl Desk {
    /// A desk opening tickets through `opened`.
    pub fn new(opened: ShopOpenedProvider) -> Self {
        Self { opened }
    }
}

/// A container whose fields reach snapfit through di.
#[di::container(crate = di)]
#[static_dispatch_for(Ledger as Ledgers)]
#[static_dispatch_for(Named as Names)]
#[cfg_attr(all(), extend_static_dispatch(Ledgers, [Memory]))]
pub struct Shop {
    #[singleton(fallible = true, build = constructor(load))]
    loaded: Loaded,

    #[singleton(implementation = Postgres, build = default)]
    ledger: Arc<Ledgers>,

    #[singleton(implementation = Postgres, build = default)]
    name: Names,

    #[singleton(deps = [loaded], build = factory)]
    chosen: Ledgers,

    #[transient(implementation = Memory, build = default)]
    spare: Ledgers,

    #[transient(context = &Request, fallible = true, error = std::io::Error, build = factory)]
    opened: Opened,

    #[transient(deps = [opened], context = &Request, fallible = true, build = constructor(fetch))]
    fetched: Fetched,

    #[singleton(deps = [opened])]
    desk: Arc<Desk>,
}

impl ShopFactories for Shop {
    fn build_chosen(inputs: ShopChosenInputs) -> Ledgers {
        let ShopChosenInputs { loaded: Loaded } = inputs;
        Ledgers::of(Memory)
    }

    fn build_opened(inputs: ShopOpenedInputs<'_>) -> Result<Opened, std::io::Error> {
        let ShopOpenedInputs { context: Request } = inputs;
        Ok(Opened)
    }
}

/// The balance and the name the shop's fields give, with the balance of the
/// books di keeps through its own renamed dependency.
pub fn report() -> Result<(u32, String), di::BuildError> {
    let shop = Shop::try_new()?;
    let Opened = shop.try_get_opened(&Request)?;
    let Fetched = shop.try_get_fetched(&Request)?;
    let Opened = shop.get_desk().opened.get(&Request)?;
    let balance =
        shop.get_ledger().balance() + shop.get_chosen().balance() + shop.get_spare().balance();
    Ok((balance + di::renamed::balance(), shop.get_name().name()))
}

pub struct Mailbox;

impl Mailbox {
    pub async fn open() -> Result<Self, String> {
        Ok(Self)
    }
}

pub struct Outbox;

impl Outbox {
    pub fn new(_mailbox: Arc<Mailbox>) -> Self {
        Self
    }
}

#[di::container(crate = di, concurrent_build = true)]
pub struct Post {
    #[singleton(async = true, fallible = true, build = constructor(open))]
    mailbox: Arc<Mailbox>,
    #[singleton(deps = [mailbox])]
    outbox: Arc<Outbox>,
}
