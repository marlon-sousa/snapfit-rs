//! A deep container built concurrently, each singleton needing the one before.

use std::sync::Arc;

use snapfit::container;

/// A pallet of a stack, as high as the pallets it rests on.
pub struct Pallet {
    pub height: usize,
}

impl Pallet {
    pub async fn on_the_floor() -> Self {
        Self { height: 1 }
    }

    pub async fn on(below: Arc<Self>) -> Self {
        Self {
            height: below.height + 1,
        }
    }
}

/// `Warehouse`, whose pallets are written from the floor up.
macro_rules! warehouse {
    ($bottom:ident; $($pallet:ident on $below:ident;)*) => {
        #[container(concurrent_build = true, field_defaults(async = true))]
        pub struct Warehouse {
            #[singleton(build = constructor(on_the_floor))]
            $bottom: Arc<Pallet>,
            $(
                #[singleton(deps = [$below], build = constructor(on))]
                $pallet: Arc<Pallet>,
            )*
        }
    };
}

warehouse! {
    p1;
    p2 on p1;
    p3 on p2;
    p4 on p3;
    p5 on p4;
    p6 on p5;
    p7 on p6;
    p8 on p7;
    p9 on p8;
    p10 on p9;
    p11 on p10;
    p12 on p11;
    p13 on p12;
    p14 on p13;
    p15 on p14;
    p16 on p15;
    p17 on p16;
    p18 on p17;
    p19 on p18;
    p20 on p19;
    p21 on p20;
    p22 on p21;
    p23 on p22;
    p24 on p23;
    p25 on p24;
    p26 on p25;
    p27 on p26;
    p28 on p27;
    p29 on p28;
    p30 on p29;
}
