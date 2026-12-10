# What this version supports

This edition of **The Snapfit Book** covers the **`0.5`** releases of `snapfit`. It needs Rust **`1.85.0`** or newer, and your own crate can use any edition from 2018 on.

## Who 0.5 is for

`0.5` fits small and medium applications whose components are built when the program starts, whether building one waits for the network, can fail, or both: command-line tools, background workers, and web services with databases, payment providers and other clients to connect before they serve anyone. It runs on whichever async runtime the application already uses, and needs none of its own. It does one thing, and does it well: it builds a graph of components, shared or made for every use, from one struct, and checks that graph while the program compiles.

## What it does

| Capability | Details |
| :--- | :--- |
| **Plain domain types** | Services, repositories and controllers need no attribute, trait or import of `snapfit` ([Chapter 6](06-pure-domain-types.md)); a trait dispatched statically carries one attribute ([Chapter 13](13-static-dispatch.md)). |
| **Shared components** | Every `#[singleton]` field of a `#[container]` is built once, and its getter returns a clone of it, which for an `Arc<T>` field, or a type that shares its insides, such as a pool, is the same value, and for any other a copy; fields can be `Arc<T>`, wrapped for you, or any `T: Clone` ([Chapter 5](05-installing-and-first-singleton.md), [Chapter 7](07-wiring-dependencies-and-constructors.md)). |
| **Dependencies by name** | `deps = [...]` lists the fields a component needs, passed to its constructor in that order ([Chapter 7](07-wiring-dependencies-and-constructors.md)), or by name to a factory or a builder ([Chapter 10](10-passing-dependencies-by-name.md)). |
| **Ways to build a field** | `new` by default, `build = default`, `build = constructor(<fn>)`, and `field_defaults(leaf_build = default)` for a whole container ([Chapter 7](07-wiring-dependencies-and-constructors.md)); `build = factory` and `build = builder` ([Chapter 10](10-passing-dependencies-by-name.md)). |
| **Construction order worked out when compiling** | Fields can be declared in any order; each is built after the fields it needs ([Chapter 8](08-read-the-container-know-the-graph.md)). |
| **Several components of one type** | Fields are told apart by name, without wrapper types ([Chapter 9](09-multiple-instances-of-the-same-type.md)). |
| **Choosing an implementation** | A field's concrete type is the choice; or the field is a trait object, built from the type its `implementation` names, or by a factory that chooses while the program starts. Services take a trait object ([Chapter 11](11-choosing-an-implementation.md)). |
| **Static dispatch** | `#[snapfit::static_dispatch]` on a trait of your own, and `static_dispatch_for` on the container, give one type for a closed list of implementations, whose calls are a `match` the compiler can inline; test stand-ins join the list under `cfg_attr(test, ...)` ([Chapter 13](13-static-dispatch.md), [Chapter 14](14-choosing-static-or-dynamic-dispatch.md)). |
| **Components that can fail** | A field marked `fallible = true` is built by a constructor, builder or factory that returns a `Result`. With a fallible singleton, the container is built by `try_new()`, which returns the first failure as a `BuildError` naming its field ([Chapter 15](15-when-building-can-fail.md)); a fallible transient has `try_get_<field>()` instead, which, when every field of its chain that can fail names its `error = <Type>`, returns an enum with one variant per failing field, or a `BuildError` otherwise; it leaves `new()` alone ([Chapter 17](17-values-only-the-caller-knows.md)). |
| **Components made for every use** | A `#[transient]` field is built anew by every `get_<field>()`; a singleton that needs one receives its provider, whose `get()` builds a new value, and `get_<field>_provider()` hands one to code outside the container ([Chapter 16](16-a-fresh-value-for-every-use.md)). |
| **Components that wait while they are built** | A field marked `async = true` is built by a constructor, builder or factory that is awaited. With an async singleton, the container is built by `new().await` or `try_new().await`, and its getters still never wait ([Chapter 18](18-waiting-while-the-shop-starts.md)); `concurrent_build = true` starts each singleton as soon as what it needs is built ([Chapter 19](19-starting-several-things-at-once.md)), and builds the fresh async values of a transient's getter together; an async transient has a getter, and a provider's `get`, that are awaited ([Chapter 20](20-fresh-values-that-wait.md)). |
| **Defaults for a whole container** | `field_defaults(leaf_build = ..., async = ..., fallible = ...)` says once how fields that don't say are built; a field's own setting wins ([Chapter 7](07-wiring-dependencies-and-constructors.md), [Chapter 18](18-waiting-while-the-shop-starts.md)). |
| **Values only the caller knows** | `context = <Type>` on a transient makes its getter and its provider's `get` take a value, borrowed or owned, which a factory receives and other transients pass on ([Chapter 17](17-values-only-the-caller-knows.md)). |
| **Mistakes refused when compiling** | Unknown dependencies and cycles, every one in the same build, each at its field ([Chapter 21](21-mistakes-caught-by-the-compiler.md)). |

## What it doesn't do

If you have used dependency injection before, some questions probably came to mind while reading. Here are the ones that usually come first, and how `0.5` answers them:

1. **Can the container run its builds in parallel, on several threads?** No. A concurrent build takes turns on the one task that awaits `new()`, or the getter, which is all that waiting on the network needs, and keeps `snapfit` free of any runtime ([Chapter 19](19-starting-several-things-at-once.md)).
2. **Can I pass values in?** Not to the container: `new()` takes no arguments, so a configuration component reads its own settings, for example from environment variables, in its constructor. A transient can take a value from whoever asks for it, with `context` ([Chapter 17](17-values-only-the-caller-knows.md)).
3. **Can a field be a trait object without writing code?** Yes, when it is an `Arc` of one. A field typed `Arc<dyn PaymentGateway>` names the type to build with `implementation = StripeGateway`. Any other trait object, such as a `Box<dyn PaymentGateway>`, and a choice made while the program starts, are built in a factory ([Chapter 11](11-choosing-an-implementation.md)).
4. **Can a trait of another crate be dispatched statically?** No. Only a trait of your own crate can carry `#[snapfit::static_dispatch]`, and a trait with a supertrait of another crate, such as `Display`, can't be dispatched statically either. Such traits are dispatched dynamically, as trait objects ([Chapter 14](14-choosing-static-or-dynamic-dispatch.md)).
5. **Can a test replace one field of a container?** No. A test that needs different components declares its own container ([Chapter 11](11-choosing-an-implementation.md), [Chapter 12](12-testing-a-service-on-its-own.md)). A test of one service builds that service directly, with stand-ins for what it asks for ([Chapter 12](12-testing-a-service-on-its-own.md)).
6. **Can a container be generic?** No. `struct ShopContainer<T>` is refused.

Some of these may come in later versions. We plan small, frequent releases rather than one large one, because `0.5` is already useful as it is. We don't promise what each release will hold, or when.
