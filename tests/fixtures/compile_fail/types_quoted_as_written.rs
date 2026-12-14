use std::sync::Arc;
use snapfit::container;

pub trait Store {}
pub struct Config;
impl Config { pub fn new() -> Self { Self } }
pub struct Report;

#[container]
pub struct App {
    #[singleton(build = constructor(Config::new))]
    a: Arc<Config>,
    #[singleton(build = Vec::<u8>::new)]
    b: Arc<Config>,
    #[transient(context(Vec::<u8>))]
    c: Report,
    #[singleton(implementation = (Foo<{ 1 < 2 }>, Foo<{ 2 > 1 }>, _))]
    e: Arc<dyn Store>,
    #[singleton(implementation = ([u8; 2 & 3], Foo<{ a && b }>, _))]
    f: Arc<dyn Store>,
    #[singleton(implementation = (Box<dyn Fn(u8) + ?Sized>, _))]
    g: Arc<dyn Store>,
    #[singleton(implementation = (std::vec::Vec<std::string::String>, std::collections::HashMap<std::string::String, u8>, _))]
    h: Arc<dyn Store>,
    #[singleton(implementation = (Foo<u8, 'b>, _))]
    i: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { #[allow(unused)] let r = ..5; (|x: usize| x + 1)(f()?) }], _))]
    j: Arc<dyn Store>,
}

#[container(crate = foo("x < y , z"))]
pub struct Other {
    #[singleton]
    config: Arc<Config>,
}

pub struct Foo<T, U>(T, U);

#[container]
pub struct Third {
    #[transient(context = &'b Foo<u8, 'b>)]
    report: Report,

}

#[container]
pub struct Fourth {
    #[transient(context = 1 < 2)]
    compared: Report,
}

#[container]
pub struct Fifth {
    #[transient(context = a < b && c > d)]
    compared: Report,
    #[singleton(implementation = ([u8; { let x: Vec<u8> = v; 1 }], _))]
    k: Arc<dyn Store>,
    #[singleton(implementation = ([u8; match N { _ => |y: u8| y }], _))]
    l: Arc<dyn Store>,
    #[singleton(implementation = (Foo<u8>, a < b))]
    m: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { (|x: u8| -> Vec<u8> { vec![x] })(1); 1 }], _))]
    n: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { S { a: const { 1 }, b: c < d }; 1 }], _))]
    o: Arc<dyn Store>,
    #[singleton(implementation = (Foo<u8>, a < b && c))]
    p: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { let S { a, b }: S<u8> = s; 1 }], _))]
    q: Arc<dyn Store>,
    #[singleton(implementation = ([u8; { m!(a -> b < c); 1 }], _))]
    r: Arc<dyn Store>,
}
