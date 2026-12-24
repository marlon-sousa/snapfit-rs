# Fresh values that wait

In [Chapter 17](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/17-values-only-the-caller-knows.md), our shop priced shipping itself, from a price per kilometre in its configuration. Our carrier would rather tell us the price for each parcel, and it answers over the network. So every quote now waits for the carrier, while the shop is open, every time a customer asks. The waiting of [Chapter 18](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/18-waiting-while-the-shop-starts.md) happened once, before the doors opened. This waiting happens again and again, so let's teach transients to wait.

## A quote the carrier gives us

The carrier is an ordinary singleton. Asking it for a price is an `async fn`, which says when it's asked, so that we can watch:

Rust, from the program [`ch20_a_quote_from_the_carrier`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_from_the_carrier.rs)

```rust
pub struct Carrier {
    cents_per_km: u32,
}

impl Carrier {
    pub fn new() -> Self {
        Self { cents_per_km: 15 }
    }

    pub async fn price(&self, city: &str, distance_km: u32) -> u32 {
        println!("Asking the carrier about {city}...");
        over_the_network().await;
        self.cents_per_km * distance_km
    }
}
```

The quote is still a transient, made fresh for every customer, with the customer's address as its context, as in Chapter 17. What's new is `async = true`:

Rust, from the program [`ch20_a_quote_from_the_carrier`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_from_the_carrier.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    carrier: Arc<Carrier>,

    #[transient(deps = [carrier], context = &Address, async = true, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,
}
```

`async = true` on a transient means the same as on a singleton: what builds it is awaited. Here that's its factory, which is now an `async fn` that awaits the carrier:

Rust, from the program [`ch20_a_quote_from_the_carrier`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_from_the_carrier.rs)

```rust
impl ShopContainerFactories for ShopContainer {
    async fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        let address = inputs.context;
        let cents = inputs
            .carrier
            .price(&address.city, address.distance_km)
            .await;
        ShippingQuote::new(&address.city, cents)
    }
}
```

The difference is when the waiting happens. A singleton is built once, inside `new()`. A transient is built every time someone asks for one, so its getter is what waits. `get_quote` keeps its name, and becomes an `async fn` we await:

Rust, from the program [`ch20_a_quote_from_the_carrier`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_from_the_carrier.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new();
    let ana = Address {
        city: "Porto".to_string(),
        distance_km: 40,
    };

    println!("Ana: {}", shop.get_quote(&ana).await.describe());
    println!("Ana: {}", shop.get_delivery(&ana).await.describe());
}
```

It prints:

What `ch20_a_quote_from_the_carrier` prints, recorded in [`ch20_a_quote_from_the_carrier.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch20_a_quote_from_the_carrier.txt)

```text
Asking the carrier about Porto...
Ana: shipping to Porto: 600 cents
Asking the carrier about Porto...
Ana: a delivery is booked, shipping to Porto: 600 cents
```

Look at the first line of `main`: `ShopContainer::new()`, with no `.await`. Our container has no async singleton, so it is built at once, as in Chapter 17. A transient is never built while the container is, so an async transient can't make the container async, just as, in Chapter 17, a transient that could fail couldn't make it fail.

Think of a bakery that bakes bread to order. Opening the bakery in the morning takes no time at all, because no bread is baked yet. Each customer then waits for their own loaf. Chapter 18 was the opposite, a bakery that bakes everything before it opens.

## Waiting follows the chain

The shop also books deliveries, as in Chapter 17. A delivery is built from a fresh quote, by its own `new`, which waits for nothing:

Rust, from the program [`ch20_a_quote_from_the_carrier`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_from_the_carrier.rs)

```rust
pub struct Delivery {
    quote: ShippingQuote,
}

impl Delivery {
    pub fn new(quote: ShippingQuote) -> Self {
        Self { quote }
    }

    pub fn describe(&self) -> String {
        format!("a delivery is booked, {}", self.quote.describe())
    }
}
```

Look back at the container: `delivery` doesn't say `async = true`. Yet in `main`, we await `get_delivery`. That's because a delivery can't be built until its quote is, and the quote has to wait for the carrier. So the delivery's getter waits too.

Waiting follows the chain of values a transient is built from, the way failure did in Chapter 17. A transient's getter is async when the transient says `async = true`, or when any transient it receives as a fresh value has an async getter, however far down the chain. A transient writes `async = true` only when what builds it is itself awaited. `Delivery::new` isn't, so `delivery` says nothing, and we never have to keep the two settings in step by hand.

Both settings combine. A quote that is async and can fail, `async = true, fallible = true`, has `try_get_quote()` as an `async fn`, and we write `try_get_quote(&ana).await` to get its `Result`.

## A till that awaits its quotes

A singleton that needs a transient receives its provider, as in [Chapter 16](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/16-a-fresh-value-for-every-use.md). When the transient is async, so is its provider's `get`:

Rust, from the program [`ch20_awaiting_a_provider`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_awaiting_a_provider.rs)

```rust
pub struct Till {
    quotes: ShopContainerQuoteProvider,
}

impl Till {
    pub fn new(quotes: ShopContainerQuoteProvider) -> Self {
        println!("The till is ready.");
        Self { quotes }
    }

    pub async fn price(&self, address: &Address) -> String {
        self.quotes.get(address).await.describe()
    }
}
```

`Till::new` takes the provider and keeps it. Nothing waits there. The till awaits the provider later, in its own `async fn price`, each time a customer asks:

Rust, from the program [`ch20_awaiting_a_provider`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_awaiting_a_provider.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    carrier: Arc<Carrier>,

    #[transient(deps = [carrier], context = &Address, async = true, build = factory)]
    quote: ShippingQuote,

    #[singleton(deps = [quote])]
    till: Arc<Till>,
}
```

Rust, from the program [`ch20_awaiting_a_provider`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_awaiting_a_provider.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new();
    let till = shop.get_till();
    let bruno = Address {
        city: "Braga".to_string(),
        distance_km: 90,
    };
    println!("At the till, Bruno: {}", till.price(&bruno).await);

    in_a_task(&shop).await;
}
```

Here's the important part: the till is a singleton built by an ordinary `new`, and the container is still built by `ShopContainer::new()`, without waiting. A singleton is never made async by a transient. It receives the provider, not a value, so there is nothing to wait for while it is built. The waiting moves to wherever the singleton calls `get`.

The provider's type keeps its name, `ShopContainerQuoteProvider`. Only its `get` changed, and it changed in a way the compiler sees. When the quote became async, every place that called `get` without `.await` stopped compiling, so nobody can miss it.

### Into another task

As in Chapter 16, `get_quote_provider()` hands a provider to code outside the container. The provider owns what it needs, so it can be moved into a task of its own, here one started with tokio's `spawn`:

Rust, from the program [`ch20_awaiting_a_provider`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_awaiting_a_provider.rs)

```rust
async fn in_a_task(shop: &ShopContainer) {
    let quotes = shop.get_quote_provider();
    let web_order = tokio::spawn(async move {
        let carla = Address {
            city: "Lisbon".to_string(),
            distance_km: 310,
        };
        quotes.get(&carla).await.describe()
    });
    match web_order.await {
        Ok(quote) => println!("Online, Carla: {quote}"),
        Err(error) => println!("The web order's task failed: {error}"),
    }
}
```

The whole program prints:

What `ch20_awaiting_a_provider` prints, recorded in [`ch20_awaiting_a_provider.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch20_awaiting_a_provider.txt)

```text
The till is ready.
Asking the carrier about Braga...
At the till, Bruno: shipping to Braga: 1350 cents
Asking the carrier about Lisbon...
Online, Carla: shipping to Lisbon: 4650 cents
```

A `spawn` that may run the task on another thread asks for a `Send` future, and the future of `get` is `Send` when the provider is `Sync`, which it is when the singletons it holds are, and when building the transient is `Send`. It holds the provider for as long as it waits, which is why both are needed. A borrowed context must be `Sync` too, for the same reason. Our `Carrier` and our `Address` are, and the compiler checks this at the `spawn`.

The container's own async getters, such as `get_quote`, borrow the container while they wait, so their future is `Send` only when the container is `Sync`. When a task needs to outlive the borrow, moving a provider into it, as we did, is the simpler way.

## A context across the wait

The address is borrowed, as in Chapter 17, and a borrow now has to last a little longer. `get_quote(&ana)` holds on to `&ana` until its future is finished, because the factory reads the address on both sides of its `.await`. That's ordinary Rust: the compiler won't let `ana` go away while a quote for it is still being made. An owned context, `context = Address`, moves into the future instead.

## Who can wait for an async quote

Not everyone can await, so it helps to know who can:

1. **Code outside the container,** through `get_quote(&address)` or `get_quote_provider()`, in any `async fn`.
2. **A singleton, in its own async methods,** like our till. An async singleton may also await a provider once in its constructor, but then it keeps that one value for good, which is its own choice to make.
3. **A transient built by an async factory,** while it is built, through the provider in its inputs.

A sync factory can store a provider in the value it builds, but it can't await it. `snapfit` offers no blocking `get`, because blocking would need a runtime, and `snapfit` doesn't assume one.

## Several fresh values at once

A delivery now needs two answers from the network: a quote from the carrier, and an insurance price from the insurer. Both are async transients, made fresh for the delivery's address:

Rust, from the program [`ch20_a_quote_and_an_insurance_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_and_an_insurance_at_once.rs)

```rust
pub struct ShippingQuote {
    cents: u32,
}

impl ShippingQuote {
    pub async fn ask(_carrier: Arc<Carrier>, address: &Address) -> Self {
        over_the_network(200).await;
        Self {
            cents: 15 * address.distance_km,
        }
    }
}

pub struct Insurance {
    cents: u32,
}

impl Insurance {
    pub async fn ask(_insurer: Arc<Insurer>, address: &Address) -> Self {
        over_the_network(100).await;
        Self {
            cents: 2 * address.distance_km,
        }
    }
}

pub struct Delivery {
    quote: ShippingQuote,
    insurance: Insurance,
}

impl Delivery {
    pub fn new(quote: ShippingQuote, insurance: Insurance) -> Self {
        Self { quote, insurance }
    }

    pub fn total_cents(&self) -> u32 {
        self.quote.cents + self.insurance.cents
    }
}
```

Neither needs the other, so there's no reason to wait for one before asking for the other. [Chapter 19](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/19-starting-several-things-at-once.md)'s setting covers this too:

Rust, from the program [`ch20_a_quote_and_an_insurance_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_and_an_insurance_at_once.rs)

```rust
#[container(concurrent_build = true)]
pub struct ShopContainer {
    #[singleton]
    carrier: Arc<Carrier>,

    #[singleton]
    insurer: Arc<Insurer>,

    #[transient(deps = [carrier], context = &Address, async = true, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [insurer], context = &Address, async = true, build = factory)]
    insurance: Insurance,

    #[transient(deps = [quote, insurance], context = &Address)]
    delivery: Delivery,
}
```

With `concurrent_build = true`, the fresh async values that a transient's getter needs, or its provider's `get`, are built concurrently, each as soon as what it needs is ready. Our stand-in for the network keeps count again, as in Chapter 19, so we can see it:

Rust, from the program [`ch20_a_quote_and_an_insurance_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_and_an_insurance_at_once.rs)

```rust
/// How many trips have started since the delivery was asked for.
static TRIPS_STARTED: AtomicUsize = AtomicUsize::new(0);
/// Whether, when the first trip ended, both had already started.
static BOTH_UNDER_WAY: AtomicBool = AtomicBool::new(false);
/// Whether a trip has ended since the delivery was asked for.
static ONE_ENDED: AtomicBool = AtomicBool::new(false);

/// Stands in for a trip over the network that takes this long: it waits without holding the thread,
/// and notes whether both trips were under way when the first one ended.
async fn over_the_network(milliseconds: u64) {
    TRIPS_STARTED.fetch_add(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
    if !ONE_ENDED.swap(true, Ordering::SeqCst) {
        BOTH_UNDER_WAY.store(TRIPS_STARTED.load(Ordering::SeqCst) == 2, Ordering::SeqCst);
    }
}
```

Let's ask for a delivery:

Rust, from the program [`ch20_a_quote_and_an_insurance_at_once`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch20_a_quote_and_an_insurance_at_once.rs)

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new();
    let ana = Address {
        city: "Porto".to_string(),
        distance_km: 40,
    };

    let delivery = shop.get_delivery(&ana).await;
    println!(
        "A delivery to {} costs {} cents.",
        ana.city,
        delivery.total_cents()
    );
    println!(
        "The quote and the insurance were both under way before the first one ended: {}.",
        BOTH_UNDER_WAY.load(Ordering::SeqCst)
    );
}
```

It prints:

What `ch20_a_quote_and_an_insurance_at_once` prints, recorded in [`ch20_a_quote_and_an_insurance_at_once.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch20_a_quote_and_an_insurance_at_once.txt)

```text
A delivery to Porto costs 680 cents.
The quote and the insurance were both under way before the first one ended: true.
```

Both trips were under way before the first one ended, so a delivery takes about as long as the slower of the two. Notice that the container has no async singleton at all. `concurrent_build` is accepted because an async transient gives it something to build concurrently, and `ShopContainer::new()` still doesn't wait.

Everything Chapter 19 said about a concurrent build holds for each call of the getter. If one of the values can fail and does, no new build starts, the builds already running finish, and every value built is dropped. The getter's `try_` form then returns that first failure.

## What the compiler checks

1. **The same rules as an async singleton.** `async` takes `true` or `false`, and `build = default` can't build an async transient, because `Default::default()` can't be awaited.
2. **A forgotten `.await` doesn't compile.** A getter or a provider's `get` that is async returns a future. Code that uses it as a value is refused, and the compiler suggests adding `.await`.
3. **A `Send` future is checked where it is needed,** such as a `spawn`, which names the value that isn't `Send` or `Sync`.

## Which problem this solves

1. **Mixed responsibilities** ([Chapter 1](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/01-a-service-that-builds-its-own-dependencies.md)): the till asks for a quote and awaits it; how a quote is fetched from the carrier stays in the quote's factory.
2. **Ordering by hand** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): a delivery's getter awaits its quote first, in the right order, without anyone building the quote to hand it over.
3. **An invisible graph** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): which values wait for the network is written on their fields, and the waiting reaches everything built from them on its own.

## Remember

1. `async = true` on a transient makes its getter an `async fn`, and its provider's `get` too; both keep their names.
2. Waiting follows the chain of values: a transient built from a fresh value of an async transient has an async getter without saying `async = true`.
3. A transient never makes the container async, and a singleton that receives an async transient's provider stays sync; it awaits the provider in its own async methods.
4. A provider owns what it needs, so it can be moved into a task; its `get` is `Send` when the provider is `Sync` and building the transient is `Send`.
5. A borrowed context stays borrowed until the getter's future is finished; an owned one moves into it.
6. `snapfit` has no blocking `get`: whoever needs the value awaits it.
7. Under `concurrent_build = true`, the fresh async values a getter needs are built concurrently, and the first failure ends the build as it does for singletons.
