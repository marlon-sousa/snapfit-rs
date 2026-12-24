# Waiting while the shop starts

Until now, every constructor in our shop has answered at once. Real services aren't always so quick. Our database lives on another machine, Stripe wants us to sign in before it takes a payment, and the mail server has to say hello before it sends a confirmation. Each of them waits for an answer from the network before it is ready. Let's see what waiting means in Rust, and then teach the container to wait for us.

## Waiting without standing still

Think of a waiter in a busy restaurant. A waiter who takes an order to the kitchen and stands at the hatch until the dish is ready serves one table at a time, and the rest of the room waits too. A good waiter hands the order in, serves other tables while the kitchen cooks, and comes back when the dish is ready.

An ordinary Rust function that waits for the network is the first waiter: the thread that runs it does nothing until the answer arrives. An `async fn` is the second one. Calling it doesn't run it yet. It gives back a *future*, a piece of work that can pause at every `.await`, where it would otherwise wait, and let something else run on the same thread until its answer arrives. Asynchronous code, *async* for short, is code written this way.

### Concurrent and parallel

Two words often come up here, and they mean different things:

1. **Concurrent** means several pieces of work are in progress during the same stretch of time, taking turns. Our good waiter serves ten tables concurrently, but is only ever at one of them.
2. **Parallel** means several pieces of work are running at the very same instant. Three waiters serve three tables in parallel.

The two can overlap. Three waiters who each serve ten tables are working in parallel, and each of them is also working concurrently. Async is a way to be concurrent: one thread keeps many pieces of work going by switching between them while each one waits. Whether anything also runs in parallel depends on how many threads run them. This chapter waits for one thing at a time, and [Chapter 19](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/19-starting-several-things-at-once.md) lets the shop wait for several at once.

### What you need to run it

A future doesn't run on its own. Something has to poll it, which means asking it to make progress, putting it aside while it waits, and coming back when what it waits for is ready. That something is an *async runtime*. Rust's standard library doesn't include one, so a program that uses async picks one, such as tokio or smol, and starts it in its `main`.

Every example in this book runs on tokio, because it's the runtime you're most likely to meet. That's a choice for the examples, not something `snapfit` asks of you: smol, or any other runtime, works just as well. A program that does the same adds `tokio = { version = "1", features = ["macros", "rt", "time"] }` under `[dependencies]` in its `Cargo.toml`. Each `main` is then an `async fn` marked `#[tokio::main(flavor = "current_thread")]`, which starts a runtime on the program's one thread and runs `main` on it. That's all the `rt` feature gives, and all our examples need. A plain `#[tokio::main]` starts a runtime on several threads instead, and asks for the `rt-multi-thread` feature too.

`snapfit` itself depends on no runtime. What it writes is plain `async fn`s and `.await`s, so the container runs on whichever runtime your program already uses. Where an example calls tokio by name, such as `tokio::spawn` or `tokio::time::sleep`, your runtime has a function that does the same.

## A shop that waits as it starts

To keep every example running the same way, one small function stands in for a trip over the network. It sleeps for a moment, the way async code sleeps: it lets go of the thread while it waits:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
/// Stands in for a trip over the network: it waits without holding the thread.
async fn over_the_network() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}
```

The database now connects with an `async fn`. It says when it starts and when it's done, so that we can watch the shop start:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
pub struct Database {
    address: String,
}

impl Database {
    pub async fn connect(config: Arc<ShopConfig>) -> Self {
        println!(
            "The database is connecting to {}...",
            config.database_address
        );
        over_the_network().await;
        println!("The database is connected.");
        Self {
            address: config.database_address.clone(),
        }
    }

    pub fn address(&self) -> &str {
        &self.address
    }
}
```

Stripe signs in the same way:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
pub trait PaymentGateway: Send + Sync {
    fn name(&self) -> String;
}

pub struct StripeGateway {
    account: String,
}

impl StripeGateway {
    pub async fn sign_in(account: &str) -> Self {
        println!("Stripe is signing in as {account}...");
        over_the_network().await;
        println!("Stripe is signed in.");
        Self {
            account: account.to_string(),
        }
    }
}

impl PaymentGateway for StripeGateway {
    fn name(&self) -> String {
        format!("Stripe, as {}", self.account)
    }
}
```

And the mailer is built through a builder, as in [Chapter 10](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/10-passing-dependencies-by-name.md). bon writes a builder for an `async fn` too. Its setters stay ordinary calls, and only its last call, `build()`, is awaited:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
pub struct Mailer {
    server: String,
}

#[bon::bon]
impl Mailer {
    #[builder(start_fn = builder)]
    pub async fn new(config: Arc<ShopConfig>) -> Self {
        println!("The mailer is greeting {}...", config.mail_server);
        over_the_network().await;
        println!("The mailer is ready.");
        Self {
            server: config.mail_server.clone(),
        }
    }

    pub fn server(&self) -> &str {
        &self.server
    }
}
```

None of this mentions `snapfit`. These are plain async constructors, the kind any Rust library for databases, payments or mail would give you.

## Saying that a field is awaited

Here is the container. The three fields that wait say `async = true`:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], async = true, build = factory)]
    payments: Arc<dyn PaymentGateway>,

    #[singleton(deps = [config], async = true, build = builder)]
    mailer: Arc<Mailer>,

    #[singleton(deps = [db, payments, mailer])]
    orders: Arc<OrderService>,
}
```

`async = true` tells the container: "what builds this field is awaited." It works with every way of building a field we have met. For `db`, the container awaits `Database::connect(config).await`. For `mailer`, it awaits only the builder's finish, `Mailer::builder().config(config).build().await`. For `payments`, the factory itself is an `async fn`:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
impl ShopContainerFactories for ShopContainer {
    async fn build_payments(inputs: ShopContainerPaymentsInputs) -> Arc<dyn PaymentGateway> {
        let ShopContainerPaymentsInputs { config } = inputs;
        Arc::new(StripeGateway::sign_in(&config.payment_account).await)
    }
}
```

Sync and async methods sit side by side in the same `ShopContainerFactories` trait. Only the methods of async fields are `async fn`. It's Rust's own `async fn` in a trait, with no extra crate and no boxing.

One way of building can't wait, and that's `build = default`. `Default::default()` returns its value at once, and there is nothing in it to await. So an async field is built by its `new`, a constructor, a factory or a builder, which are all things that can be awaited. The same goes for `implementation`, from [Chapter 11](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/11-choosing-an-implementation.md), and for static dispatch, from [Chapter 13](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/13-static-dispatch.md): the type they name is built by its own constructor, awaited.

`config` and `orders` say nothing, so they stay sync. `OrderService::new` takes the database, the gateway and the mailer once they are ready, and never waits for anything. It doesn't need to know that they had to wait.

## Opening the shop

One async field makes the whole container async. `ShopContainer::new()` is now an `async fn`, so we await it:

Rust, from the program [`ch18_waiting_while_the_shop_starts`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_waiting_while_the_shop_starts.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new().await;
    println!("The shop is open.");

    let orders = shop.get_orders();
    println!("{}.", orders.describe());
    println!(
        "Asking again waits for nothing, and gives the same service: {}.",
        Arc::ptr_eq(&orders, &shop.get_orders())
    );
}
```

It prints:

What `ch18_waiting_while_the_shop_starts` prints, recorded in [`ch18_waiting_while_the_shop_starts.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch18_waiting_while_the_shop_starts.txt)

```text
The database is connecting to orders.db.internal:5432...
The database is connected.
Stripe is signing in as acct_shop...
Stripe is signed in.
The mailer is greeting mail.internal:25...
The mailer is ready.
The shop is open.
orders are stored at orders.db.internal:5432, paid through Stripe, as acct_shop and confirmed by mail from mail.internal:25.
Asking again waits for nothing, and gives the same service: true.
```

Let's look at what happened:

1. **Every singleton was built, in order, before the shop opened.** The container awaited the database, then Stripe, then the mailer, each after the fields it needs and each finished before the next one started, then built the order service from all three. Only then did `new().await` hand us the shop.
2. **The getters don't wait.** `get_orders()` has no `.await`. The container exists only once every singleton is built, so there is nothing left to wait for when we ask, and the getter is exactly as quick as it was in [Chapter 5](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/05-installing-and-first-singleton.md).
3. **Nothing else changed.** We still ask for the same `Arc` every time, and our services are still plain Rust.

Think of a shop on its opening morning. Before the doors open, someone switches on the lights, starts the card machine and waits for it to connect, and fills the shelves. Customers never see any of that. Once the doors open, everything they reach for is already there.

`ShopContainer::new()` keeps its name. Rust names an async function like any other, and if we forget the `.await`, the compiler tells us so and suggests adding it. That's also why making one field async can't go unnoticed: every place that called `new()` stops compiling until it awaits it.

An async container implements the `snapfit::AsyncContainer` trait, the async twin of `Container`. It has no `Default`, because `Default::default()` can't wait.

## When waiting can fail

A database on the network may not answer, as it didn't in [Chapter 15](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/15-when-building-can-fail.md). Here `connect` waits and then returns a `Result`:

Rust, from the program [`ch18_when_waiting_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_when_waiting_can_fail.rs)

```rust
#[derive(Debug)]
pub struct ConnectError {
    pub address: String,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "nothing answered at {}", self.address)
    }
}

impl Error for ConnectError {}

pub struct Database {
    address: String,
}

impl Database {
    pub async fn connect(config: Arc<ShopConfig>) -> Result<Self, ConnectError> {
        let address = config.database_address.clone();
        over_the_network().await;
        if DATABASE_ANSWERS.load(Ordering::SeqCst) {
            Ok(Self { address })
        } else {
            Err(ConnectError { address })
        }
    }

    pub fn address(&self) -> &str {
        &self.address
    }
}
```

Our shop is small, so two of its four fields wait and can fail. In a real service, with its database, its payment provider, its mail server, its message queue and its cache, most fields would. Writing `async = true, fallible = true` on each of them gets repetitive, and a container can say it once instead, with `field_defaults`:

Rust, from the program [`ch18_when_waiting_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_when_waiting_can_fail.rs)

```rust
#[container(field_defaults(async = true, fallible = true))]
pub struct ShopContainer {
    #[singleton(async = false, fallible = false)]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], build = factory)]
    payments: Arc<dyn PaymentGateway>,

    #[singleton(deps = [db, payments], async = false, fallible = false)]
    orders: Arc<OrderService>,
}
```

`field_defaults(async = true, fallible = true)` sets what a field is when it doesn't say. `db` and `payments` say nothing, so both are awaited and can fail. `config` and `orders` are neither, and say so with `async = false, fallible = false`. A field's own setting always wins over the default.

The factory of `payments` is now both: an `async fn` that returns a `Result`:

Rust, from the program [`ch18_when_waiting_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_when_waiting_can_fail.rs)

```rust
impl ShopContainerFactories for ShopContainer {
    async fn build_payments(
        inputs: ShopContainerPaymentsInputs,
    ) -> Result<Arc<dyn PaymentGateway>, Box<dyn Error + Send + Sync>> {
        let ShopContainerPaymentsInputs { config } = inputs;
        match config.payment_provider.as_str() {
            "stripe" => Ok(Arc::new(StripeGateway::sign_in().await)),
            other => Err(format!("no payment provider is called {other}").into()),
        }
    }
}
```

A container with a fallible singleton is built by `try_new()`, as in Chapter 15, and an async one awaits it. Let's open the shop, pull the cable, and try again:

Rust, from the program [`ch18_when_waiting_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch18_when_waiting_can_fail.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    open_the_shop().await;
    DATABASE_ANSWERS.store(false, Ordering::SeqCst);
    open_the_shop().await;
}

async fn open_the_shop() {
    match ShopContainer::try_new().await {
        Ok(shop) => println!("The shop is open: {}.", shop.get_orders().describe()),
        Err(error) => {
            println!("The shop could not open: {error}.");
            if let Some(cause) = error.source() {
                println!("Its own error: {cause}.");
            }
        }
    }
}
```

It prints:

What `ch18_when_waiting_can_fail` prints, recorded in [`ch18_when_waiting_can_fail.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch18_when_waiting_can_fail.txt)

```text
The shop is open: orders are stored at orders.db.internal:5432 and paid through Stripe.
The shop could not open: snapfit could not build the field `db` of `ShopContainer`.
Its own error: nothing answered at orders.db.internal:5432.
```

Everything Chapter 15 said still holds. The first failure stops the build, the fields already built are dropped, the fields after it are never built, and the error is the same `snapfit::BuildError`, naming the field that failed and keeping its own error whole. This container implements `snapfit::AsyncFallibleContainer`, the async twin of `FallibleContainer`.

## Handing the start to another task

Most programs simply await `ShopContainer::new()` in `main`, as we did. Sometimes we'd rather start the shop in a task of its own, with a runtime's `spawn`. A `spawn` asks for a future that is `Send`, one that can move to another thread while it waits, because the runtime may run the task on any of its threads.

The future of `new()` is `Send` when every field's build is `Send` and every singleton is `Send`, because the singletons already built are held while the next one is awaited. Our shop meets both conditions, because its constructors hold nothing tied to one thread, and its services are `Send`. A field holding an `Rc`, for example, would make the future stay on its thread. You don't need to check this yourself: the compiler checks it wherever the future has to be `Send`, such as the `spawn` call, and tells you which value isn't.

The traits make no such promise, so that every async container implements its trait, whatever its fields hold. Code that is generic over `AsyncContainer` can't yet ask for a `Send` future, because Rust doesn't yet have a stable way to say so for an `async fn` in a trait.

A caller can also give up waiting. If the future of `new()` is dropped before it finishes, for example because a timeout ran out, the singletons already built are dropped, and the one being built stops at the `.await` it was waiting on, as with any async function.

## What the compiler checks

1. **`async` takes a value.** It is `async = true` or `async = false`, as `fallible` is. A bare `async` is refused, asking for `async = true`.
2. **An awaited field is built by something that can be awaited.** A field whose constructor is an `async fn` but that doesn't say `async = true` gets a future where its value belongs, and the compiler refuses it.
3. **`build = default` can't be awaited.** A field built by `Default` can't be async, whether it says `async = true` itself or gets it from `field_defaults`.

Here is the third rule at work. `config` is built by `Default`, and the container's defaults make it async:

Rust, the program [`ch18_default_cannot_wait`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/compile-errors/ch18_default_cannot_wait.rs). **Does not compile**

```rust
//! Chapter 18: a field built by `Default` that the container's `field_defaults` make async.

use snapfit::container;
use std::sync::Arc;

#[derive(Default)]
pub struct ShopConfig;

pub struct Database;

impl Database {
    pub async fn connect(_config: Arc<ShopConfig>) -> Self {
        Self
    }
}

#[container(field_defaults(async = true))]
pub struct ShopContainer {
    #[singleton(build = default)]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,
}

fn main() {}
```

What the compiler says about `ch18_default_cannot_wait`, recorded in [`ch18_default_cannot_wait.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/compile-errors/ch18_default_cannot_wait.txt)

```text
error: field 'config' is async, from the container's field_defaults, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited
  --> book/compile-errors/ch18_default_cannot_wait.rs:19:5
   |
19 |     #[singleton(build = default)]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The message states the fact, and names the ways out, since only we know which one is right: `config` can say `async = false`, as our `config` did above, or it can be built by something that is awaited.

## Which problem this solves

1. **Ordering by hand** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): a composition root written by hand has to await each component in the right order, and check each `Result`; the container awaits them in the order it works out, and stops at the first failure.
2. **An invisible graph** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): which components wait while the program starts is written on the container, next to how each one is built.
3. **Mixed responsibilities** ([Chapter 1](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/01-a-service-that-builds-its-own-dependencies.md)): `OrderService` takes a database that is already connected, and never has to know that connecting meant waiting.

## Remember

1. An `async fn` returns a future, which a runtime such as tokio runs; `snapfit` needs no runtime of its own, and its containers run on yours.
2. Concurrent means several pieces of work in progress, taking turns; parallel means running at the same instant. Async gives you concurrency.
3. Mark a field `async = true` when what builds it, `new`, a named constructor, a builder's finish or a factory, is awaited; `build = default` can't be.
4. A container with an async singleton is built with `new().await`, or `try_new().await` when a singleton can also fail; it implements `AsyncContainer` or `AsyncFallibleContainer`, and has no `Default`.
5. Getters of singletons never wait, because the container exists only once every singleton is built.
6. `#[container(field_defaults(async = true, fallible = true))]` sets what a field is when it doesn't say; a field's own `async` or `fallible` always wins.
7. The future of `new()` is `Send` when every build is and every singleton is; the compiler checks it where it's needed, such as a `spawn`.
