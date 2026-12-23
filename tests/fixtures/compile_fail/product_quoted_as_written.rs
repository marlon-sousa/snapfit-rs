use std::sync::Arc;
use snapfit::container;

pub trait Store {}
pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container]
pub struct App {
    #[singleton(implementation = ([u8; 2 * 2], _))]
    store: Arc<dyn Store>,
    #[singleton(implementation = x - 1)]
    other: Arc<dyn Store>,
    #[singleton]
    config: Arc<Config>,
    #[singleton[fallible = 1 < 2, deps = [config]]]
    third: Arc<Config>,
    #[singleton[implementation = Foo<u8>, fallible = a < b]]
    fourth: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { fn f() -> ! { loop {} } 1 }], _))]
    fifth: Arc<dyn Store>,
    #[singleton[fallible = true,, deps = [config]]]
    sixth: Arc<Config>,
    #[singleton(implementation = (Foo<u8>, |x| x))]
    seventh: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { (f as fn() -> Vec<u8>)(); 1 }], _))]
    eighth: Arc<dyn Store>,
    #[transient(context = (a < b, c > d))]
    ninth: Config,
    #[transient(context = [Foo<u8>, |x| x])]
    tenth: Config,
    #[singleton(implementation = (Foo<u8>,, |x| x))]
    eleventh: Arc<dyn Store>,
}
