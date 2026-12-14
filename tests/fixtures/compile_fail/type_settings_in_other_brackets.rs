use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }
pub trait Store {}
pub struct Disk;
impl Disk { pub fn new() -> Self { Self } }
impl Store for Disk {}
pub struct Memory;
impl Store for Memory {}

#[container]
pub struct App {
    #[singleton(build = factory, implementations[Disk, Memory])]
    first: Arc<dyn Store>,
    #[singleton(build = factory, implementations{Disk})]
    second: Arc<dyn Store>,
    #[singleton(build = factory, implementations[])]
    third: Arc<dyn Store>,
    #[singleton(implementation{})]
    fourth: Arc<dyn Store>,
    #[singleton(implementation(Disk, Memory))]
    fifth: Arc<dyn Store>,
    #[transient(context[u8; 4], fallible = true, error{})]
    report: Config,
    #[transient(context{Config, Disk}, fallible = true, error(Config,))]
    summary: Config,
}
