//! Facade: snapfit's procedural macros, which hand their input to the
//! expansion handler; nothing else of this crate is public.

mod adapters;
mod domain;
mod expansion;
#[cfg(test)]
mod test_support;
mod use_cases;

use proc_macro::TokenStream;

/// Turns a struct into a dependency injection container.
///
/// Each field is marked `#[singleton]` or `#[transient]`. A singleton's
/// settings say how it is built and which other fields it depends on, by
/// name, such as `#[singleton(deps = [config])]`. The macro checks the whole
/// graph at compile time, makes a synchronous container implement
/// `snapfit::Container`, or `snapfit::FallibleContainer` when a singleton
/// is fallible, and gives each field a getter, `get_<field>()`.
/// A container with an async singleton is built by
/// `new().await`, or `try_new().await` when it can fail, and implements
/// `snapfit::AsyncContainer` or `snapfit::AsyncFallibleContainer` instead;
/// its singletons' getters stay synchronous.
///
/// Two settings of the container itself concern its fields as a whole.
/// `#[container(field_defaults(leaf_build = default, async = true, fallible = true))]`
/// says once what a field that does not say gets: `leaf_build` is how the
/// fields with no `deps` and no `build` of their own are built, and `async`
/// and `fallible` reach every field, singleton or transient. Each of the
/// three is optional, and a field's own setting always wins, such as the
/// `async = false, fallible = false` a field built by `Default` needs there,
/// since `Default` can neither be awaited nor fail.
/// `#[container(concurrent_build = true)]` builds each singleton as soon as
/// the singletons it needs are built, instead of one after another, and
/// builds the fresh async values a transient receives concurrently too; it
/// is refused on a container with nothing async.
///
/// A field marked `#[transient]`, with the same settings, plus `context` and
/// `error`, is left out of the struct and built afresh on every call of its
/// getter. A transient that is awaited, itself with `async = true` or through
/// a fresh value it receives, has an `async fn` getter, and its provider's
/// `get` is an `async fn` too. A transient that can fail, itself or through a
/// fresh value it receives, has `try_get_<field>()` instead, which returns
/// the first error as a `snapfit::BuildError`, or, when every field of its
/// chain that can fail names its error with `error = <Type>`, as the
/// generated enum `<Container><Field>Error`, with one variant for each of
/// those fields. A transient with `context = <Type>` takes that value as its
/// getter's argument, owned or borrowed. If a factory builds it, the factory
/// receives the context as `context` in its inputs; otherwise it passes the
/// context to each transient it depends on whose context is the same type.
/// Every transient has a provider, `<Container><Field>Provider`, whose `get`
/// builds a fresh value as the getter does, and the container's
/// `get_<field>_provider()` hands one out. A singleton receives the provider
/// of each transient it depends on. So does a transient that depends on one
/// whose context it cannot supply: it has no context or a different one, or
/// a factory builds it, which then passes any context it chooses.
///
/// A field typed as a trait object, `Arc<dyn Trait>`, names the type the
/// container builds with `implementation = <Type>`. A container can also
/// dispatch a trait marked `#[snapfit::static_dispatch]` statically:
/// `#[static_dispatch_for(Trait as Name)]`, written under `#[container]`,
/// declares `Name`, a type alias that holds one of a closed list of the
/// trait's implementations. Fields typed `Name` or `Arc<Name>` add theirs to
/// the list with `implementation = <Type>`, or, beside `build = factory`,
/// with `implementations = [A, B]`, the variants the factory may return;
/// `#[extend_static_dispatch(Name, [Mock])]` adds others, such as a test's
/// under `#[cfg_attr(test, ...)]`. `Name::of(value)` wraps an implementation
/// into its variant, and calling the trait on a `Name` reaches the
/// implementation it holds through a `match`.
///
/// A crate that depends on snapfit under another name, such as
/// `di = { package = "snapfit", version = "0.5" }`, writes
/// `#[di::container(crate = di)]`, so that the code the macro writes reaches
/// snapfit through `di` instead of `::snapfit`.
///
/// Use it through the `snapfit` crate, as `snapfit::container`.
/// [The Snapfit Book](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/), in the
/// edition of this release, teaches it step by step, with
/// [fields typed as their trait](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/11-choosing-an-implementation/),
/// [static dispatch](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/13-static-dispatch/),
/// [transients and providers](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/16-a-fresh-value-for-every-use/),
/// [contexts and transients that can fail](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/17-values-only-the-caller-knows/),
/// [async fields and `field_defaults`](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/18-waiting-while-the-shop-starts/),
/// [concurrent builds](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/19-starting-several-things-at-once/)
/// and [async transients](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/20-fresh-values-that-wait/).
#[proc_macro_attribute]
pub fn container(args: TokenStream, input: TokenStream) -> TokenStream {
    expansion::container_attribute(args.into(), input.into()).into()
}

/// Lets a trait be dispatched statically, through a `match` over a closed
/// list of its implementations instead of a trait object.
///
/// Written once, on the trait, where it is defined:
/// `#[snapfit::static_dispatch] pub trait Database { ... }`. It keeps the
/// trait as written and implements it for snapfit's dispatch types, each
/// method forwarding to the implementation the value holds. Its one
/// setting, `crate = <path>`, as in `#[di::static_dispatch(crate = di)]`,
/// is for a crate that depends on snapfit under another name. It refuses,
/// at the item, what a `match` cannot forward, such as a method with no
/// receiver or an associated const.
///
/// The container then declares the type that holds the implementations,
/// with `#[static_dispatch_for(Database as Db)]` under `#[container]`, and
/// its fields typed `Db` or `Arc<Db>` name them; `Db::of(value)` wraps an
/// implementation into its variant, such as a mock a test builds by hand.
/// [The Snapfit Book](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/13-static-dispatch/), in the
/// edition of this release, teaches it, and
/// [how to choose it over a trait object](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/14-choosing-static-or-dynamic-dispatch/).
///
/// Use it through the `snapfit` crate, as `snapfit::static_dispatch`.
#[proc_macro_attribute]
pub fn static_dispatch(args: TokenStream, input: TokenStream) -> TokenStream {
    expansion::static_dispatch_attribute(args.into(), input.into()).into()
}
