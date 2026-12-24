# Starting several things at once

In [Chapter 18](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/18-waiting-while-the-shop-starts.md), our shop learned to wait while it starts. It waits patiently, one thing at a time: first the database, then Stripe, then the mail server. But none of those three needs the others. While the database is still connecting, Stripe could already be signing us in. Let's watch the time that costs us, and then let the container wait for several things at once.

## Waiting in turn

Here are the same three services, each taking a different time to answer. The database is the slowest. Our stand-in for the network also keeps count, so that we can ask afterwards whether every trip had started before the first one ended:

Rust, from the program [`ch19_several_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_several_at_once.rs)

```rust
/// How many trips have started since the shop began to open.
static TRIPS_STARTED: AtomicUsize = AtomicUsize::new(0);
/// Whether, when the first trip ended, all three had already started.
static ALL_UNDER_WAY: AtomicBool = AtomicBool::new(false);
/// Whether a trip has ended since the shop began to open.
static ONE_ENDED: AtomicBool = AtomicBool::new(false);

/// Stands in for a trip over the network that takes this long: it waits without holding the thread,
/// and notes whether every trip was under way when the first one ended.
async fn over_the_network(milliseconds: u64) {
    TRIPS_STARTED.fetch_add(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
    if !ONE_ENDED.swap(true, Ordering::SeqCst) {
        ALL_UNDER_WAY.store(TRIPS_STARTED.load(Ordering::SeqCst) == 3, Ordering::SeqCst);
    }
}

/// Forgets the trips of the last opening.
fn start_counting() {
    TRIPS_STARTED.store(0, Ordering::SeqCst);
    ONE_ENDED.store(false, Ordering::SeqCst);
}
```

Rust, from the program [`ch19_several_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_several_at_once.rs)

```rust
pub struct Database;

impl Database {
    pub async fn connect(_config: Arc<ShopConfig>) -> Self {
        over_the_network(300).await;
        Self
    }
}

pub struct StripeGateway;

impl StripeGateway {
    pub async fn sign_in(_config: Arc<ShopConfig>) -> Self {
        over_the_network(100).await;
        Self
    }
}

pub struct Mailer;

impl Mailer {
    pub async fn greet(_config: Arc<ShopConfig>) -> Self {
        over_the_network(200).await;
        Self
    }
}
```

And here is the container we know from Chapter 18:

Rust, from the program [`ch19_several_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_several_at_once.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], async = true, build = constructor(sign_in))]
    payments: Arc<StripeGateway>,

    #[singleton(deps = [config], async = true, build = constructor(greet))]
    mailer: Arc<Mailer>,

    #[singleton(deps = [db, payments, mailer])]
    orders: Arc<OrderService>,
}
```

Its `new().await` builds one singleton after another. Each async field is awaited to the end before the next one starts, so the first trip is already over when the second one begins. The output below shows it, in its first line.

That's safe, and easy to follow, but slow. The shop takes as long to start as all three trips added together, although most of that time is spent with every service just waiting for an answer.

Think of cooking dinner. You could boil the pasta, then make the sauce, then roast the vegetables, each from start to finish. Or, while the water heats, you could chop the onions, and while the oven roasts, stir the sauce. You still have two hands. You just stop standing in front of a pot that doesn't need you.

## Starting what is ready

One setting does that:

Rust, from the program [`ch19_several_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_several_at_once.rs)

```rust
#[container(concurrent_build = true)]
pub struct QuickShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], async = true, build = constructor(sign_in))]
    payments: Arc<StripeGateway>,

    #[singleton(deps = [config], async = true, build = constructor(greet))]
    mailer: Arc<Mailer>,

    #[singleton(deps = [db, payments, mailer])]
    orders: Arc<OrderService>,
}
```

With `concurrent_build = true`, each singleton starts being built as soon as the singletons it needs are built. `db`, `payments` and `mailer` all need only `config`, so all three start as soon as `config` is ready. `orders` needs all three, so it waits for the last one.

Let's start both shops:

Rust, from the program [`ch19_several_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_several_at_once.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    start_counting();
    let started = Instant::now();
    let _shop = ShopContainer::new().await;
    let in_turn = started.elapsed();
    println!(
        "One after another, all three trips were under way before the first one ended: {}.",
        ALL_UNDER_WAY.load(Ordering::SeqCst)
    );

    start_counting();
    let started = Instant::now();
    let _quick_shop = QuickShopContainer::new().await;
    let at_once = started.elapsed();
    println!(
        "Several at once, all three trips were under way before the first one ended: {}.",
        ALL_UNDER_WAY.load(Ordering::SeqCst)
    );

    println!(
        "Starting several at once was quicker: {}.",
        at_once < in_turn
    );
}
```

It prints:

What `ch19_several_at_once` prints, recorded in [`ch19_several_at_once.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch19_several_at_once.txt)

```text
One after another, all three trips were under way before the first one ended: false.
Several at once, all three trips were under way before the first one ended: true.
Starting several at once was quicker: true.
```

This time, all three trips were under way before the first one ended, and the shop opened sooner. It now takes about as long to start as its slowest trip, instead of all three added together. Which of the three starts first isn't something to rely on: `snapfit` only promises that each one starts once what it needs is ready.

This is the *concurrent* of [Chapter 18](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/18-waiting-while-the-shop-starts.md), not the *parallel*. The three builds share one task, the one that awaits `new()`, and take turns on its thread whenever one of them waits. `snapfit` starts no threads, which would need a runtime, so it works the same way on whichever runtime you use. For services that spend their start waiting on the network, taking turns is all that's needed.

The setting changes only *when* each singleton is built. The container holds the same singletons, its getters return the same things, and its types don't change. Without the setting, or with `concurrent_build = false`, the build stays one after another, as before.

## When one of them fails

Starting several things at once raises a question that waiting in turn never had to answer. What if one of them fails while another is still running?

Here Stripe refuses to sign us in, quickly, while the database is still connecting. The database says when its connection is closed, so we can see what happens to it:

Rust, from the program [`ch19_the_first_failure`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_the_first_failure.rs)

```rust
pub struct Database;

impl Database {
    pub async fn connect(_config: Arc<ShopConfig>) -> Result<Self, String> {
        over_the_network(300).await;
        println!("The database is connected.");
        Ok(Self)
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        println!("The database connection is closed.");
    }
}

pub struct StripeGateway;

impl StripeGateway {
    pub async fn sign_in(config: Arc<ShopConfig>) -> Result<Self, String> {
        over_the_network(100).await;
        println!("Stripe refuses the sign-in.");
        Err(format!("the account {} is closed", config.payment_account))
    }
}

pub struct OrderService;

impl OrderService {
    pub fn new(_db: Arc<Database>, _payments: Arc<StripeGateway>) -> Self {
        println!("The order service is ready.");
        Self
    }
}
```

The container is async and fallible through its `field_defaults`, as in Chapter 18, and builds concurrently:

Rust, from the program [`ch19_the_first_failure`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_the_first_failure.rs)

```rust
#[container(concurrent_build = true, field_defaults(async = true, fallible = true))]
pub struct ShopContainer {
    #[singleton(async = false, fallible = false)]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], build = constructor(sign_in))]
    payments: Arc<StripeGateway>,

    #[singleton(deps = [db, payments], async = false, fallible = false)]
    orders: Arc<OrderService>,
}
```

Let's try to open it:

Rust, from the program [`ch19_the_first_failure`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch19_the_first_failure.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    match ShopContainer::try_new().await {
        Ok(_) => println!("The shop is open."),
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

What `ch19_the_first_failure` prints, recorded in [`ch19_the_first_failure.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch19_the_first_failure.txt)

```text
Stripe refuses the sign-in.
The database is connected.
The database connection is closed.
The shop could not open: snapfit could not build the field `payments` of `ShopContainer`.
Its own error: the account acct_closed is closed.
```

Here's what happened, in order:

1. **Both trips started together.** The database and Stripe each need only `config`, so both were under way when Stripe, the quicker one, answered.
2. **Stripe failed first.** From then on, no new build started. The order service needs Stripe, so it is never built. Its "ready" line never appears.
3. **The database was left to finish.** It was already connecting, so the container let it complete, instead of dropping it halfway through.
4. **Everything built was dropped whole.** The database connected, and its connection was closed properly, because the shop wasn't going to open.
5. **`try_new()` returned the first failure,** a `BuildError` naming `payments`, with Stripe's own error kept whole, as in [Chapter 15](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/15-when-building-can-fail.md).

Why let the database finish instead of stopping it at once? Stopping a future in the middle of its `.await` drops it right there, halfway through whatever it was doing, such as a handshake with a server. After a failure, `snapfit` never does that to a build. Every build then either runs to its end or never starts, so a failure next door never leaves a service half open. The price is time: a shop that fails takes as long to give up as the slowest build that was already running.

Two things still stop a build in the middle. If another build panics, the panic reaches whoever called `new()` or `try_new()`, and the builds still running are dropped. And if the caller gives up waiting, for example because a timeout ran out, every running build stops at the `.await` it was waiting on, as in [Chapter 18](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/18-waiting-while-the-shop-starts.md).

## What sharing asks for

When builds run one after another, each singleton is handed to the next build and that's that. When they run at once, the builds that need the same singleton share it while they all wait. Here, three builds share `config`.

That matters when you hand the future of `new()` to a `spawn`, which may move it to another thread, as Chapter 18 described. A future that may move between threads must be `Send`. Under `concurrent_build = true`, that also needs every singleton that another singleton depends on, directly or through a transient's provider, to be `Sync`, which means it can be read from several threads at once. Most types are, including every type in our shop. The compiler checks it at the `spawn`, and names the type that isn't.

## What the compiler checks

1. **`concurrent_build` takes a value,** `true` or `false`, as `fallible` does.
2. **It needs something to wait for.** `concurrent_build = true` on a container with no async field is refused at the setting, because there is nothing to build concurrently. `concurrent_build = false` is accepted on any container.

## Which problem this solves

1. **Ordering by hand** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): starting independent components together by hand means grouping them into a `join!` yourself, and regrouping them every time a dependency changes. The container works out which builds can overlap from `deps`, and handles the failure of any of them.
2. **An invisible graph** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): which components start together follows from what each one needs, which is written on the container.

## Remember

1. `#[container(concurrent_build = true)]` starts each singleton as soon as the singletons it needs are built, and does the same for the fresh async values of a transient's getter ([Chapter 20](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/20-fresh-values-that-wait.md)); it is off by default, and the build then goes one after another.
2. The builds take turns on one task: they are concurrent, not parallel, and need no runtime of their own.
3. After the first failure, no new build starts, builds already running finish, everything built is dropped, and `try_new()` returns that first failure.
4. The setting changes only when things are built, never what the container holds or what its getters return.
5. A concurrent build's future is `Send` only when the singletons it shares are also `Sync`.
6. `concurrent_build = true` is refused on a container with nothing async.
