#[no_implicit_prelude]
pub mod shop {
    pub mod desks {
        use ::snapfit::{container, static_dispatch};

        #[static_dispatch]
        pub trait Named {}

        #[static_dispatch]
        pub trait Reader: Named {
            fn source(&self) -> &'static str;
        }

        #[derive(::std::clone::Clone)]
        pub struct DiskReader;

        impl DiskReader {
            pub fn new() -> Self {
                Self
            }
        }

        impl Named for DiskReader {}

        impl Reader for DiskReader {
            fn source(&self) -> &'static str {
                "disk"
            }
        }

        #[container]
        #[static_dispatch_for(Reader as Readers)]
        pub struct Desk {
            #[singleton(implementation = DiskReader)]
            reader: Readers,
        }
    }
}
