use snapfit::container;

#[derive(Clone)]
pub struct Pantry;

macro_rules! kitchen {
    ($name:ident, $field:ident) => {
        #[container]
        pub struct $name {
            #[singleton(async = true, build = factory)]
            $field: Pantry,
        }
    };
}

kitchen!(Kitchen, pantry);
