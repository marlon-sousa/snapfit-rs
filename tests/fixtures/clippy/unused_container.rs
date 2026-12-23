//! A library whose containers sit in private modules and are never used,
//! one whose transient's provider holds a singleton, one that can fail and
//! builds asynchronously, and one holding only transients, async, fallible
//! and built by Default: no lint may report a type only a container builds
//! as never constructed.

mod wiring {
    use std::sync::Arc;
    use snapfit::container;

    #[derive(Default)]
    pub struct Config;

    pub struct Cart;

    impl Cart {
        pub fn open<T>(_config: T) -> Self {
            Self
        }
    }

    #[container(field_defaults(leaf_build = default))]
    pub struct Shop {
        #[singleton]
        config: Arc<Config>,

        #[transient(deps = [config], build = constructor(open))]
        cart: Cart,
    }
}

mod failing_wiring {
    use std::sync::Arc;

    #[derive(Debug)]
    pub struct Missing;

    impl std::fmt::Display for Missing {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("the settings are missing")
        }
    }

    impl std::error::Error for Missing {}

    pub struct Settings;

    impl Settings {
        pub fn new() -> Result<Self, Missing> {
            Ok(Self)
        }
    }

    pub struct Pool;

    impl Pool {
        pub async fn new() -> Self {
            Self
        }
    }

    #[snapfit::container]
    pub struct Store {
        #[singleton(fallible = true)]
        settings: Arc<Settings>,

        #[singleton(async = true)]
        pool: Arc<Pool>,
    }
}

mod transient_wiring {
    #[derive(Debug)]
    pub struct Jammed;

    impl std::fmt::Display for Jammed {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("the part is jammed")
        }
    }

    impl std::error::Error for Jammed {}

    pub struct Piece;

    impl Piece {
        pub async fn new() -> Self {
            Self
        }
    }

    pub struct Part;

    impl Part {
        pub fn new() -> Result<Self, Jammed> {
            Ok(Self)
        }
    }

    #[derive(Default)]
    pub struct Plain;

    #[snapfit::container]
    pub struct Workshop {
        #[transient(async = true)]
        piece: Piece,

        #[transient(fallible = true)]
        _part: Part,

        #[transient(build = default)]
        plain: Plain,
    }
}

/// Opens a cart without the container.
pub fn open_cart() -> bool {
    let _cart = wiring::Cart::open(0_u8);
    true
}
