//! Containers with deprecated fields whose getters the user's own code
//! calls, which warns at each call, with the field's note, and nowhere
//! else: a singleton, a transient and its provider, a fallible transient,
//! an async one whose getter takes a context, one written raw whose
//! `deprecated` is raw too, a factory transient, and a singleton and a
//! transient deprecated through a macro, by a whole attribute, by its note
//! alone and by its word alone; a singleton and a transient deprecated with
//! an empty list, and a transient whose note `concat!` writes; and two
//! getters named by path. A deprecated container's getters warn only for
//! its field that is deprecated itself. A transient that is not deprecated
//! receives a deprecated one, and its getter does not warn.

use std::sync::Arc;

use snapfit::container;

#[derive(Default)]
pub struct Config;

#[derive(Default)]
pub struct Cart;

pub struct Till;

pub struct Shelf;

impl Shelf {
    pub fn new(_cart: Cart) -> Self {
        Self
    }
}

impl Till {
    pub fn open() -> Result<Self, std::fmt::Error> {
        Ok(Self)
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[transient]
    #[deprecated(since = "1.0.0", note = "use the basket")]
    cart: Cart,
    #[transient(build = constructor(open), fallible = true)]
    #[deprecated]
    till: Till,
    #[transient(context = &str, build = factory, async = true)]
    #[deprecated = "use the till"]
    drawer: Till,
    #[transient]
    #[r#deprecated = "use the kind"]
    r#type: Cart,
    #[transient(build = factory)]
    #[deprecated = "use the cart"]
    basket: Cart,
    #[transient(deps = [cart])]
    shelf: Shelf,
}

impl StoreFactories for Store {
    async fn build_drawer(_inputs: StoreDrawerInputs<'_>) -> Till {
        Till
    }

    fn build_basket(_inputs: StoreBasketInputs) -> Cart {
        Cart
    }
}

macro_rules! kiosk {
    ($(#[$meta:meta])*) => {
        #[container(field_defaults(leaf_build = default))]
        pub struct Kiosk {
            #[singleton]
            $(#[$meta])*
            config: Arc<Config>,
            #[transient]
            $(#[$meta])*
            cart: Cart,
        }
    };
}

kiosk!(#[deprecated = "use the store"]);

macro_rules! stall {
    ($since:literal, $note:literal, $shown:expr) => {
        #[container(field_defaults(leaf_build = default))]
        pub struct Stall {
            #[singleton]
            #[deprecated(since = $since, note = $note)]
            config: Arc<Config>,
            #[transient]
            #[deprecated = $shown]
            cart: Cart,
        }
    };
}

stall!("1.0.0", "use the kiosk", "use the shelf");

#[container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
    #[transient]
    cart: Cart,
    #[transient]
    #[deprecated = "use the store's till"]
    till: Cart,
}

macro_rules! booth {
    ($word:ident) => {
        #[container(field_defaults(leaf_build = default))]
        pub struct Booth {
            #[singleton]
            #[$word]
            config: Arc<Config>,
            #[transient]
            #[$word = "use the stall"]
            cart: Cart,
            #[singleton]
            #[deprecated()]
            db: Arc<Config>,
            #[transient]
            #[deprecated()]
            till: Cart,
            #[transient]
            #[deprecated = concat!("use ", "the shelf")]
            rack: Cart,
        }
    };
}

booth!(deprecated);

/// The deprecated container, named once.
#[allow(deprecated)]
pub type OldShop = Shop;

/// Calls every getter.
pub async fn visit(store: &Store, kiosk: &Kiosk, stall: &Stall, booth: &Booth, shop: &OldShop) {
    let _ = store.get_config();
    let _ = store.get_cart();
    let _ = store.get_cart_provider();
    let _ = store.try_get_till();
    let _ = store.get_till_provider();
    let _ = store.get_drawer("left").await;
    let _ = store.get_drawer_provider();
    let _ = store.get_shelf();
    let _ = store.get_shelf_provider();
    let _ = store.get_type();
    let _ = store.get_type_provider();
    let _ = store.get_basket();
    let _ = store.get_basket_provider();
    let _ = kiosk.get_config();
    let _ = kiosk.get_cart();
    let _ = kiosk.get_cart_provider();
    let _ = stall.get_config();
    let _ = stall.get_cart();
    let _ = booth.get_config();
    let _ = booth.get_cart();
    let _ = booth.get_db();
    let _ = booth.get_till();
    let _ = booth.get_rack();
    let _ = shop.get_config();
    let _ = shop.get_cart();
    let _ = shop.get_till();
    let _ = Store::get_config(store);
    let _ = Store::get_cart_provider;
}
