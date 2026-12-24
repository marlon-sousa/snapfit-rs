# snapfit (`snapfit-rs`)

> **Zero-Cost, Compile-Time Verified, Pure-Rust Dependency Injection Framework**

Its source, its issues, and how to contribute are in [its repository on GitHub](https://github.com/marlon-sousa/snapfit-rs).


---

## What is `snapfit`?

`snapfit` is a compile-time verified dependency injection framework designed specifically for idiomatic Rust.

Unlike dependency injection frameworks ported from Java (Spring, Dagger) or C# (.NET) that scatter `#[inject]` and `#[component]` attributes across your business logic, or dynamic service locators that rely on `TypeMap` and `dyn Any` downcasting at runtime, `snapfit` inverts the dependency declaration: **the container struct declares the wiring, leaving your domain structs 100% pure Rust.**

---

## Why snapfit?

Most Rust applications eventually face three unsatisfying choices for wiring components:

1. **Invasive component macros (`#[inject]`, `#[component]`):** Every service, repository, and controller has to import DI macros and derive framework traits. Your domain is coupled to the DI framework, and seeing the whole dependency graph requires opening dozens of files.
2. **Dynamic `TypeMap` service locators (`Arc<dyn Any + Send + Sync>`):** Missing dependencies fail at runtime, resolution pays lookup and downcasting overhead, and registering two instances of the same type (`read_db: Database` and `write_db: Database`) silently overwrites the first unless you invent wrapper newtypes.
3. **Hand-rolled `main.rs` initialization chains:** Dozens of manual `Arc::clone` calls obscure which components are shared singletons and what depends on what.

| Guarantee | Traditional Component DI | Dynamic `TypeMap` Locators | `snapfit` |
| :--- | :--- | :--- | :--- |
| **Domain pollution** | Macros and traits on every service | Services or handlers pull from locator | **Zero**: domain structs are plain Rust |
| **Where the graph lives** | Scattered across dozens of files | Hidden inside runtime registration calls | **One central `#[container]` struct** |
| **Multiple instances of one type** | Requires qualifier macros on structs | Overwrites previous entry unless wrapped in newtypes | **Native**: edges name container fields (`deps = [read_db, write_db]`) |
| **Cycle & missing-dep detection** | Build script or runtime failure | Panics or returns `None` at runtime | **Compile-time**, with the error on the offending field |
| **Resolution cost** | Vtable or generated factory | Hash lookup + `dyn Any` downcast | **Zero-cost** direct getters (`get_<name>()`) |

---

## Releases and The Snapfit Book

**The Snapfit Book** walks through the framework step by step with complete, compiled Rust programs for each release.

| Version | Book Edition | Release Notes | Highlights |
| :--- | :--- | :--- | :--- |
| **v0.5.0** (2026-12-23) | [Read the Book (v0.5.0)](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/) | [Release notes on GitHub](https://github.com/marlon-sousa/snapfit-rs/releases/tag/v0.5.0) | Async containers: singletons and transients whose construction is awaited, independent singletons started concurrently, and defaults for every field of a container. |
| **v0.4.0** (2026-12-08) | [Read the Book (v0.4.0)](https://marlon-sousa.github.io/snapfit-rs/book/v0.4.0/) | [Release notes on GitHub](https://github.com/marlon-sousa/snapfit-rs/releases/tag/v0.4.0) | Transients: a field built anew on every get, providers that make fresh values for singletons and other code, contexts the caller passes, and transients that can fail, with typed errors. |
| **v0.3.0** (2026-11-26) | [Read the Book (v0.3.0)](https://marlon-sousa.github.io/snapfit-rs/book/v0.3.0/) | [Release notes on GitHub](https://github.com/marlon-sousa/snapfit-rs/releases/tag/v0.3.0) | Static dispatch: a trait marked once with #[snapfit::static_dispatch] is dispatched through a match over a closed list of its implementations, each field naming the one it holds, instead of through a trait object. |
| **v0.2.0** (2026-11-23) | [Read the Book (v0.2.0)](https://marlon-sousa.github.io/snapfit-rs/book/v0.2.0/) | [Release notes on GitHub](https://github.com/marlon-sousa/snapfit-rs/releases/tag/v0.2.0) | Fields typed as their trait, Arc<dyn Trait>, built from the implementation they name, and fields whose construction can fail, built by a try_new() that returns the first error. |
| **v0.1.1** (2026-11-18) | [Read the Book (v0.1.1)](https://marlon-sousa.github.io/snapfit-rs/book/v0.1.1/) | [Release notes on GitHub](https://github.com/marlon-sousa/snapfit-rs/releases/tag/v0.1.1) | The same API as 0.1.0, documented for users: docs.rs shows the README and documents the container macro and the Container trait, and the README on crates.io leaves out the unstable and planned APIs and links to every edition of the book. |
| **v0.1.0** (2026-11-18) | [Read the Book (v0.1.0)](https://marlon-sousa.github.io/snapfit-rs/book/v0.1.0/) | [Release notes on GitHub](https://github.com/marlon-sousa/snapfit-rs/releases/tag/v0.1.0) | Compile-time verified dependency injection with pure-Rust domain types: singletons wired by name, each built with its constructor, Default, a factory or its type's builder, and unknown dependencies and cycles reported at compile time. |

Browse [all releases and editions](https://marlon-sousa.github.io/snapfit-rs/releases/).


---

## Quick Look

Add snapfit to your `Cargo.toml`:

```toml
[dependencies]
snapfit = "0.5"
```

Then declare the container:

```rust
use std::sync::Arc;
use snapfit::container;

// 1. Your domain types are plain Rust: no macros, no framework traits.
pub struct Config {
    pub database_url: String,
}

impl Config {
    pub fn new() -> Self {
        Self { database_url: "postgres://localhost/shop".to_string() }
    }
}

pub struct Database {
    pub url: String,
}

impl Database {
    pub fn connect(config: Arc<Config>) -> Self {
        Self { url: config.database_url.clone() }
    }
}

pub struct UserService {
    db: Arc<Database>,
}

impl UserService {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }
}

// 2. The container declares the dependency graph in one place:
#[container]
pub struct AppContainer {
    // Leaf singleton: calls Config::new()
    #[singleton]
    config: Arc<Config>,

    // Named constructor: calls Database::connect(config)
    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,

    // Calls UserService::new(db)
    #[singleton(deps = [db])]
    users: Arc<UserService>,
}

// 3. Build once, then use the typed getters:
fn main() {
    let container = AppContainer::new();
    let users = container.get_users();
    assert!(Arc::ptr_eq(&container.get_db(), &users.db));
}
```

---

## What Works Today

Each line links to the chapter of The Snapfit Book that teaches it.

* **Plain domain types:** services, repositories and controllers need no attribute, trait or import of snapfit ([chapter 6](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/06-pure-domain-types.md)); a trait dispatched statically carries one attribute ([chapter 13](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/13-static-dispatch.md)).
* **Shared components with typed getters:** each singleton is built once, and `get_<name>()` hands it out with the type you declared: the same value for an `Arc<T>` or a type that shares its insides, a copy of any other `T: Clone` ([chapter 5](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/05-installing-and-first-singleton.md)).
* **Dependencies by name:** `deps = [config, db]` passes the named fields to the constructor, so two fields of one type, such as `read_db` and `write_db`, need no wrapper types ([chapter 7](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/07-wiring-dependencies-and-constructors.md), [chapter 9](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/09-multiple-instances-of-the-same-type.md)).
* **Ways to build a field:** `new` by default, `build = constructor(connect)`, `build = default`, and `field_defaults(leaf_build = ...)` for a whole container ([chapter 7](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/07-wiring-dependencies-and-constructors.md)); a factory you write, `build = factory`, or the type's builder, `build = builder` ([chapter 10](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/10-passing-dependencies-by-name.md)).
* **Fields typed as their trait:** `#[singleton(implementation = StripeGateway)] payments: Arc<dyn PaymentGateway>` builds `StripeGateway`, while the field, its getter and every service that depends on it see only the trait object, so a swap changes one word ([chapter 11](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/11-choosing-an-implementation.md)).
* **Testing:** a test declares its own container with other implementations, or builds one service with stand-ins ([chapter 12](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/12-testing-a-service-on-its-own.md)).
* **Static dispatch:** `#[snapfit::static_dispatch]` on a trait and `#[static_dispatch_for(PriceRule as Prices)]` on the container generate a type that holds one of the trait's implementations in place, so a field typed `Prices` calls its methods through a `match`, with no pointer to follow; `extend_static_dispatch` adds implementations, such as a test's, and a factory chooses among `implementations = [..]` while the program starts ([chapter 13](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/13-static-dispatch.md), [chapter 14](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/14-choosing-static-or-dynamic-dispatch.md)).
* **Components that can fail:** `fallible = true` marks a field whose constructor, builder or factory returns a `Result`. A fallible singleton makes the container use `try_new()`, which returns the first failure as a `snapfit::BuildError` naming the field ([chapter 15](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/15-when-building-can-fail.md)); a fallible transient has `try_get_<field>()` instead, which returns an enum of its chain's failures when each names its `error = <Type>` ([chapter 17](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/17-values-only-the-caller-knows.md)).
* **Fresh values on every use:** a `#[transient]` field is built anew by every `get_<field>()`; a singleton that needs fresh values receives its provider, whose `get()` makes one, and `get_<field>_provider()` hands one to code outside the container ([chapter 16](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/16-a-fresh-value-for-every-use.md)).
* **Values only the caller knows:** `context = <Type>` on a transient makes its getter and its provider's `get` take a value, borrowed or owned, such as the request being served, which a factory receives and other transients pass on ([chapter 17](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/17-values-only-the-caller-knows.md)).
* **Fields that are awaited:** `async = true` on a field awaits what builds it, such as its type's `new`, a constructor, a factory's `async fn` or a builder's finish. An async singleton makes the container build with `new().await`, or `try_new().await` when a singleton can also fail, while a singleton's getter never waits. snapfit depends on no runtime, so the container runs on the one your program uses ([chapter 18](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/18-waiting-while-the-shop-starts.md)).
* **Starting several things at once:** `#[container(concurrent_build = true)]` starts each singleton as soon as the singletons it needs are built, and does the same for the fresh async values of a transient's getter. The builds take turns on one task; after the first failure, no new build starts, the ones already running finish, and that first failure is returned ([chapter 19](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/19-starting-several-things-at-once.md), [chapter 20](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/20-fresh-values-that-wait.md)).
* **Fresh values that wait:** an async transient's getter is awaited, `get_<field>().await`, and builds a fresh value each time, as its provider's `get` does; an async transient never makes the container async ([chapter 20](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/20-fresh-values-that-wait.md)).
* **Defaults for every field:** `#[container(field_defaults(...))]` sets, once for the whole container, whether what builds a field is awaited (`async`), whether it can fail (`fallible`), and how a field with no `deps` and no `build` of its own is built (`leaf_build`); a field's own setting wins ([chapter 7](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/07-wiring-dependencies-and-constructors.md), [chapter 18](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/18-waiting-while-the-shop-starts.md)).
* **Mistakes caught when compiling:** unknown dependencies and cycles fail `cargo build`, each at its field and every one in the same compile, and so does a misspelt setting ([chapter 21](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/21-mistakes-caught-by-the-compiler.md)).

What this version does not do yet is listed in [What this version supports](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/chapters/what-this-version-supports.md).

---

## Minimum Supported Rust Version (MSRV)

This crate requires **Rust 1.85.0** or higher, which CI checks. Your own crate can use edition 2021 or 2024.


---

## License

Dual-licensed under either of:

* Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/marlon-sousa/snapfit-rs/blob/main/LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](https://github.com/marlon-sousa/snapfit-rs/blob/main/LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.
