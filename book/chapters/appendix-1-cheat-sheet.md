# Cheat sheet

Every container attribute and field attribute in `snapfit` `0.4`, with a link to the chapter that teaches it.

## Container attributes (`#[container(...)]`)

| Declaration | What it does | Taught in |
| :--- | :--- | :--- |
| `#[container]` | Keeps the struct as written (attributes, docs, visibility) but for its transient fields, builds each singleton after the fields it needs, and generates `new()`, `Default`, `Container`, and `get_<name>()` methods, with a provider type and `get_<name>_provider()` for each transient, and `try_get_<name>()` instead of `get_<name>()` for one that can fail; with a fallible singleton, `try_new()` and `FallibleContainer` instead of `new()`, `Default` and `Container`. | [Chapter 5](05-installing-and-first-singleton.md), [Chapter 15](15-when-building-can-fail.md), [Chapter 16](16-a-fresh-value-for-every-use.md), [Chapter 17](17-values-only-the-caller-knows.md) |
| `#[container(leaf_build = default)]` | Builds every field with no `deps` and no `build` of its own with `Default`; a field's own `build` always wins. Without it, such fields call `new()`. A fallible field can't be one of them: give it a `build` of its own. | [Chapter 7](07-wiring-dependencies-and-constructors.md), [Chapter 15](15-when-building-can-fail.md) |
| `#[container(leaf_build = constructor(<fn>))]` | Builds those same fields with `<Type>::<fn>()`; `constructor(new)` is what a container does without `leaf_build`. Unless `<fn>` is `new`, a fallible field can't be one of them. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `#[di::container(crate = di)]` | For a crate whose `Cargo.toml` depends on `snapfit` under another name, such as `di = { package = "snapfit", version = "0.4" }`: the code the macro writes reaches `snapfit` through `di`. A trait it dispatches statically says the same, with `#[di::static_dispatch(crate = di)]`. | No chapter: this sheet only |

## Static dispatch

| Declaration | What it does | Taught in |
| :--- | :--- | :--- |
| `#[snapfit::static_dispatch]` on a trait | Implements the trait for `snapfit`'s dispatch types, in the trait's module, forwarding every method through a `match`. Written once, where the trait is defined; the trait must be of your own crate. | [Chapter 13](13-static-dispatch.md) |
| `#[static_dispatch_for(PriceRule as Prices)]` under `#[container]` | Declares `Prices`, a type alias with the container's visibility, for the implementations that the `implementation` of the fields typed `Prices` or `Arc<Prices>` name. | [Chapter 13](13-static-dispatch.md) |
| `#[singleton(deps = [config], build = factory, implementations = [ListPrice, SalePrice])]` on a field typed `Arc<Prices>` | Lists the implementations the field's factory may return, always in square brackets, even one, and adds them to the list of `Prices`. | [Chapter 13](13-static-dispatch.md) |
| `#[cfg_attr(test, extend_static_dispatch(Prices, [FixedPrice]))]` | Adds implementations where the condition holds, such as test stand-ins; written without `cfg_attr`, adds them to every build. Extensions only add. | [Chapter 13](13-static-dispatch.md) |
| `Prices::of(value)` | Puts an implementation in its variant; a type not on the list doesn't compile. | [Chapter 13](13-static-dispatch.md) |

## Ways to build a field (`build = ...`)

| `build` | What the container calls | Choose it when | Taught in |
| :--- | :--- | :--- | :--- |
| Left out | `<Type>::new(...)`, with the fields in `deps` in the order they are listed; for a leaf, whatever the container's `leaf_build` says. | The type has a `new` whose arguments can't be passed the wrong way round. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `build = default` | `<Type>::default()`; no `deps` allowed, and the field can't be fallible. | The type derives `Default` and needs nothing. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `build = constructor(<fn>)` | `<Type>::<fn>(...)`, with the fields in `deps` in the order they are listed. | The type's constructor has another name. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `build = builder` | `<Type>::builder()`, one setter for each name in `deps`, then `.build()`, or the `start` and `finish` it names. | The type has a builder, or can have one, such as when two of its inputs have the same type. | [Chapter 10](10-passing-dependencies-by-name.md) |
| `build = factory` | `build_<field>` of `<Container>Factories`, which you write, with the inputs by name; not beside `implementation`. | Building the field is the container's business, or the type isn't yours. | [Chapter 10](10-passing-dependencies-by-name.md), [Chapter 11](11-choosing-an-implementation.md) |

A leaf is a field with no `deps` and no `build` of its own. `leaf_build` sets how every leaf of a container is built, `new` when it is left out, and a field's own `build` always wins. A fallible field can't be a leaf that `leaf_build` builds, unless that is `constructor(new)`.

## Field attributes

| Declaration | Storage | Construction call | Taught in |
| :--- | :--- | :--- | :--- |
| `#[singleton]` | Stored in container; cloned on `get_<name>()`: the same value for an `Arc` or a type that shares its insides, such as a pool; a copy for any other. | `<Type>::new()` (auto-wrapped in `Arc::new(...)` if field type is `Arc<T>`). | [Chapter 5](05-installing-and-first-singleton.md) |
| `#[singleton(deps = [a, b])]` | Stored in container; cloned on `get_<name>()`. | `<Type>::new(a.clone(), b.clone())`. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `#[singleton(build = default)]` | Stored in container; cloned on `get_<name>()`. | `<Type>::default()`; no `deps` allowed. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `#[singleton(deps = [a], build = constructor(from_a))]` | Stored in container; cloned on `get_<name>()`. | `<Type>::from_a(a.clone())`. | [Chapter 7](07-wiring-dependencies-and-constructors.md) |
| `#[singleton(deps = [a, b], build = factory)]` | Stored in container; cloned on `get_<name>()`. | `<Container>Factories::build_<name>(<Container><Name>Inputs { a: a.clone(), b: b.clone() })`, which you implement; the field may be a trait object or a statically dispatched type. | [Chapter 10](10-passing-dependencies-by-name.md), [Chapter 11](11-choosing-an-implementation.md), [Chapter 13](13-static-dispatch.md) |
| `#[singleton(deps = [a], implementation = StripeGateway)]` on `Arc<dyn Trait>` | Stored in container as declared; cloned on `get_<name>()`. | `Arc::new(<StripeGateway>::new(a.clone()))`, converted to the trait object; `build = constructor(...)`, `default` and `builder` work on `StripeGateway`. The getter and every dependent see `Arc<dyn Trait>`. | [Chapter 11](11-choosing-an-implementation.md) |
| `#[singleton(deps = [a], implementation = MemberPrice)]` on `Arc<Prices>` or `Prices` | Stored in container as declared; cloned on `get_<name>()`. | `Arc::new(Prices::of(<MemberPrice>::new(a.clone())))`, without `Arc::new` on a `Prices` field; `build = constructor(...)`, `default` and `builder` work on `MemberPrice`. The getter and every dependent see the field's type. | [Chapter 13](13-static-dispatch.md) |
| `#[singleton(deps = [a, label = b], build = builder)]` | Stored in container; cloned on `get_<name>()`. | `<Type>::builder().a(a.clone()).label(b.clone()).build()`. | [Chapter 10](10-passing-dependencies-by-name.md) |
| `#[singleton(deps = [a], build = builder(start = make, finish = done))]` | Stored in container; cloned on `get_<name>()`. | `<Type>::make().a(a.clone()).done()`. | [Chapter 10](10-passing-dependencies-by-name.md) |
| `#[singleton(deps = [a], fallible = true, build = constructor(connect))]` | Stored in container; cloned on `get_<name>()`. | `<Type>::connect(a.clone())`, which returns a `Result`; its error becomes the `snapfit::BuildError` that `try_new()` returns. Works with `new`, a named constructor, a builder and a factory, whose `build_<name>` then returns `Result<FieldType, Box<dyn Error + Send + Sync>>`. | [Chapter 15](15-when-building-can-fail.md) |
| `#[transient(deps = [a])]` | Not stored: left out of the container's struct, and its type needs no `Clone`. | `<Type>::new(a.clone())` on every `get_<name>()`, or any other `build`, `leaf_build` or `implementation` a singleton can use. A transient that lists another transient receives a fresh value of it, or its provider when it can't supply that transient's context. | [Chapter 16](16-a-fresh-value-for-every-use.md) |
| `#[transient(deps = [a], context = &Address, build = factory)]` | Not stored. | `get_<name>(&address)`, and the provider's `get(&address)`, call `build_<name>(<Container><Name>Inputs { a: a.clone(), context: &address })`; the context may also be owned (`context = Address`). Built any other way, the transient doesn't receive its context, and passes it to the transients in its `deps` that take the same context type. | [Chapter 17](17-values-only-the-caller-knows.md) |
| `#[transient(deps = [a], fallible = true, build = constructor(open))]` | Not stored. | `try_get_<name>()`, with no `get_<name>()`, returns `Result<Type, snapfit::BuildError>`, and so do its provider's `get` and every transient built from a fresh value of it; the container stays infallible. `BuildError::downcast` takes the field's own error back, when it is an error type. | [Chapter 17](17-values-only-the-caller-knows.md) |
| `#[transient(deps = [a], fallible = true, error = OpenFailed, build = factory)]` | Not stored. | What builds the field returns `Result<Type, OpenFailed>`. When every field of a transient's chain that can fail names its `error`, its `try_get_<name>()` and its provider's `get` return `<Container><Name>Error`, an enum with one variant per failing field, named after that field, which converts into `snapfit::BuildError` with `?`. | [Chapter 17](17-values-only-the-caller-knows.md) |
| `#[singleton(deps = [cart])]` where `cart` is a transient | Stored in container; cloned on `get_<name>()`. | `<Type>::new(carts)`, where `carts` is a `<Container>CartProvider`: the singleton, or its factory's inputs, receives the provider of `cart`, whose `get()` builds a new value; `get_cart_provider()` hands one out from the container. | [Chapter 16](16-a-fresh-value-for-every-use.md) |
