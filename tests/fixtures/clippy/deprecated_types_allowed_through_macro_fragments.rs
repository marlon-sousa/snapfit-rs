//! Containers that a `macro_rules!` writes from fragments of several kinds: the
//! allows as `meta`, the lint they name as `path` and `tt`, and the
//! deprecated type as `ty` and `path`, held, built by a function or a
//! builder, and lent to a factory. Nothing warns.

#[deprecated]
#[derive(Default)]
pub struct Old;

pub struct OldBuilder;

#[allow(deprecated)]
impl Old {
    pub fn open() -> Self {
        Self
    }

    pub fn builder() -> OldBuilder {
        OldBuilder
    }
}

#[allow(deprecated)]
impl OldBuilder {
    pub fn first(self, _old: Old) -> Self {
        self
    }

    pub fn second(self, _old: std::sync::Arc<Old>) -> Self {
        self
    }

    pub fn build(self) -> Old {
        Old
    }
}

macro_rules! shop {
    ($container:meta, $field:meta, $lint:path, $token:tt, $ty:ty, $path:path, $open:ident) => {
        #[snapfit::container]
        #[$container]
        pub struct Shop {
            #[singleton(build = constructor($open))]
            #[$field]
            kept: std::sync::Arc<$ty>,
            #[transient(build = constructor($open))]
            #[$field]
            fresh: $ty,
            #[transient(deps = [first = fresh, second = kept], build = builder)]
            #[allow($lint)]
            built: $ty,
            #[transient(build = default)]
            #[allow($token)]
            plain: $path,
            #[transient(build = factory, context = &$ty)]
            #[$field]
            lent: $ty,
        }

        #[allow(deprecated)]
        impl ShopFactories for Shop {
            fn build_lent(_inputs: ShopLentInputs<'_>) -> $ty {
                <$ty>::open()
            }
        }
    };
}

pub mod on_the_container {
    #[allow(deprecated)]
    use super::Old;

    shop!(
        allow(deprecated),
        allow(dead_code),
        deprecated,
        deprecated,
        Old,
        Old,
        open
    );
}

pub mod on_the_fields {
    #[allow(deprecated)]
    use super::Old;

    shop!(
        allow(dead_code),
        expect(deprecated),
        deprecated,
        deprecated,
        Old,
        Old,
        open
    );
}
