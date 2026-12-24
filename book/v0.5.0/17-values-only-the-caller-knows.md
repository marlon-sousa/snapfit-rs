# Values only the caller knows

In [Chapter 16](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/16-a-fresh-value-for-every-use.md), every cart was built from what the container already had: the shop's configuration. Our shop now wants to quote shipping, and a shipping quote needs one more thing, which the container can't have: the customer's address. Only the code that serves the customer knows it, and only at the moment it asks. Let's teach the container to take that value from its caller, and then to say "no" when a quote can't be made.

## A quote needs an address

Here is what a quote needs. The shop's configuration says how much a kilometre costs, and the customer's address says where the parcel goes and how far that is:

Rust, from the program [`ch17_a_quote_for_each_address`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_for_each_address.rs)

```rust
pub struct ShopConfig {
    pub cents_per_km: u32,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self { cents_per_km: 15 }
    }
}
```

Rust, from the program [`ch17_a_quote_for_each_address`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_for_each_address.rs)

```rust
pub struct Address {
    pub city: String,
    pub distance_km: u32,
}
```

The quote itself is plain Rust, built from a city and a price:

Rust, from the program [`ch17_a_quote_for_each_address`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_for_each_address.rs)

```rust
pub struct ShippingQuote {
    city: String,
    cents: u32,
}

impl ShippingQuote {
    pub fn new(city: &str, cents: u32) -> Self {
        Self {
            city: city.to_string(),
            cents,
        }
    }

    pub fn describe(&self) -> String {
        format!("shipping to {}: {} cents", self.city, self.cents)
    }
}
```

With what we know so far, we'd be stuck. The quote is a transient, made fresh for every customer, but `get_quote()` has no way to hear about the address. We could build a quote without one and fill the address in later, but then every quote spends a while half built, and nothing stops someone from reading its price before the address arrives. Or the till could compute the price itself, from the configuration and the address, but then the till has two jobs: serving customers, and knowing how shipping is priced.

Think of a tailor. The shop has the fabric, the thread and the patterns, and it knows how to cut and sew. But it can't make your suit until you come in and give it one thing that only you have: your measurements. You don't bring the fabric, and the tailor doesn't guess your size.

## The caller brings the context

A transient says what its caller must bring with `context = <Type>`. Here the quote asks for a borrowed `Address`, and it is built by a factory:

Rust, from the program [`ch17_a_quote_for_each_address`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_for_each_address.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, build = factory)]
    quote: ShippingQuote,
}
```

The factory is where the shop's things and the caller's address meet. Its inputs hold the field's `deps`, as in [Chapter 10](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/10-passing-dependencies-by-name.md), and one more field, `context`, holding what the caller passed:

Rust, from the program [`ch17_a_quote_for_each_address`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_for_each_address.rs)

```rust
impl ShopContainerFactories for ShopContainer {
    fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        let address = inputs.context;
        let cents = inputs.config.cents_per_km * address.distance_km;
        ShippingQuote::new(&address.city, cents)
    }
}
```

`ShopContainerQuoteInputs<'_>` has a lifetime because it holds a borrowed address. The factory reads the address while it builds the quote, and gives it back when it returns.

Now `get_quote` takes the address. Ana and Bruno ask for a quote, and Ana asks again:

Rust, from the program [`ch17_a_quote_for_each_address`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_for_each_address.rs)

```rust
fn main() {
    let shop = ShopContainer::new();
    let ana = Address {
        city: "Porto".to_string(),
        distance_km: 40,
    };
    let bruno = Address {
        city: "Braga".to_string(),
        distance_km: 90,
    };

    println!("Ana: {}", shop.get_quote(&ana).describe());
    println!("Bruno: {}", shop.get_quote(&bruno).describe());
    println!("Ana again: {}", shop.get_quote(&ana).describe());
}
```

It prints:

What `ch17_a_quote_for_each_address` prints, recorded in [`ch17_a_quote_for_each_address.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch17_a_quote_for_each_address.txt)

```text
Ana: shipping to Porto: 600 cents
Bruno: shipping to Braga: 1350 cents
Ana again: shipping to Porto: 600 cents
```

Every call builds a new quote, as for any transient, and every quote is built for the address it was given. Because the context is borrowed, the caller keeps it: we passed `&ana` twice, and could have passed it to any other getter that takes an `&Address`.

A context can also be owned, such as `context = Address`. The getter then takes the address by value and moves it into the factory, which may keep it in the value it builds. Choose a borrow when the caller still needs the value afterwards, and an owned context when what you build should keep it. An owned context that is passed on to several dependencies, the way the next section passes a borrowed one, is cloned for each of them but the last, so its type must then be `Clone`.

A context is one type, so the caller passes one value. When a transient needs several things from its caller, put them in one struct, as `Address` puts the city and the distance together: two values of the same type can't be swapped by mistake, and adding a field later changes your struct, not every getter.

## Passing the context on

Booking a delivery needs a quote for the same address. `Delivery` is built by its own `new`, and takes the quote:

Rust, from the program [`ch17_passing_the_address_on`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_passing_the_address_on.rs)

```rust
pub struct Delivery {
    quote: ShippingQuote,
}

impl Delivery {
    pub fn new(quote: ShippingQuote) -> Self {
        Self { quote }
    }

    pub fn book(&self) -> String {
        format!("booked, {}", self.quote.describe())
    }
}
```

`Delivery::new` has no use for the address itself. But the delivery's quote does, so `delivery` declares the same context as `quote`, and lists `quote` in its `deps`:

Rust, from the program [`ch17_passing_the_address_on`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_passing_the_address_on.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,

    #[singleton(deps = [quote])]
    till: Arc<Till>,
}

impl ShopContainerFactories for ShopContainer {
    fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        let address = inputs.context;
        let cents = inputs.config.cents_per_km * address.distance_km;
        ShippingQuote::new(&address.city, cents)
    }
}
```

When we ask for a delivery, we pass the address once:

Rust, from the program [`ch17_passing_the_address_on`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_passing_the_address_on.rs)

```rust
fn deliver(shop: &ShopContainer, ana: &Address) {
    println!("{}", shop.get_delivery(ana).book());
}
```

The container builds a fresh quote with that address, and hands the quote to `Delivery::new`. A transient that isn't built by a factory never receives its context itself; it only passes it on, to every transient in its `deps` that takes the same context type, written the same way: `self::Address` and `Address` count as two types here. Our code never builds the quote first to hand it over: the container does, in the right order.

### A provider takes the context too

The container above also has a till, a singleton, which lists `quote`. As in Chapter 16, a singleton receives the quote's provider. The provider's `get` now takes the address, like the getter:

Rust, from the program [`ch17_passing_the_address_on`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_passing_the_address_on.rs)

```rust
pub struct Till {
    quotes: ShopContainerQuoteProvider,
}

impl Till {
    pub fn new(quotes: ShopContainerQuoteProvider) -> Self {
        Self { quotes }
    }

    pub fn price(&self, customer: &str, address: &Address) -> String {
        format!("{customer}: {}", self.quotes.get(address).describe())
    }
}
```

The till prices any address it's given, without ever knowing what a kilometre costs:

Rust, from the program [`ch17_passing_the_address_on`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_passing_the_address_on.rs)

```rust
fn at_the_till(shop: &ShopContainer, ana: &Address, bruno: &Address) {
    let till = shop.get_till();
    println!("{}", till.price("Ana", ana));
    println!("{}", till.price("Bruno", bruno));
}
```

The whole program prints:

What `ch17_passing_the_address_on` prints, recorded in [`ch17_passing_the_address_on.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch17_passing_the_address_on.txt)

```text
booked, shipping to Porto: 600 cents
Ana: shipping to Porto: 600 cents
Bruno: shipping to Braga: 1350 cents
```

A field that can't supply a transient's context receives its provider and passes the context itself, when it asks: a singleton, like the till; a transient with no context, or with a context of another type; and a transient built by a factory, even one with the same context, whose factory reaches the provider in its inputs and calls `get` with any context it chooses, such as `inputs.quote.get(inputs.context)`.

## When a quote can't be made

Our shop doesn't deliver everywhere. A quote for an address outside the delivery area should be a "no", with a reason, not a price. That is an error of its own, written as any Rust error is:

Rust, from the program [`ch17_a_quote_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_can_fail.rs)

```rust
#[derive(Debug)]
pub struct OutsideDeliveryArea {
    pub city: String,
}

impl fmt::Display for OutsideDeliveryArea {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "we don't deliver to {} yet", self.city)
    }
}

impl Error for OutsideDeliveryArea {}
```

The quote says `fallible = true`, exactly as a field did in [Chapter 15](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/15-when-building-can-fail.md), and its factory returns a `Result`:

Rust, from the program [`ch17_a_quote_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_can_fail.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, fallible = true, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,
}

impl ShopContainerFactories for ShopContainer {
    fn build_quote(
        inputs: ShopContainerQuoteInputs<'_>,
    ) -> Result<ShippingQuote, Box<dyn Error + Send + Sync>> {
        let address = inputs.context;
        if address.distance_km > DELIVERY_AREA_KM {
            return Err(Box::new(OutsideDeliveryArea {
                city: address.city.clone(),
            }));
        }
        let cents = inputs.config.cents_per_km * address.distance_km;
        Ok(ShippingQuote::new(&address.city, cents))
    }
}
```

A transient that can fail has no `get_quote`. Its getter is `try_get_quote`, which returns a `Result`, and its provider's `get` returns the same `Result`. The delivery can't fail on its own, but it is built from a fresh quote, which can, so it has `try_get_delivery` as well: a failure follows the chain of values a transient is built from, and the first one stops the build.

Let's book a delivery to Porto, and one to Faro:

Rust, from the program [`ch17_a_quote_can_fail`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_a_quote_can_fail.rs)

```rust
fn deliver(shop: &ShopContainer, address: &Address) {
    match shop.try_get_delivery(address) {
        Ok(delivery) => println!("{}", delivery.book()),
        Err(error) => {
            println!("{error}");
            if let Some(reason) = error.source() {
                println!("because {reason}");
            }
            match error.downcast::<OutsideDeliveryArea>() {
                Ok(outside) => println!("offer pickup in the shop instead of {}", outside.city),
                Err(other) => println!("something else went wrong: {other}"),
            }
        }
    }
}

fn main() {
    let shop = ShopContainer::new();
    deliver(
        &shop,
        &Address {
            city: "Porto".to_string(),
            distance_km: 40,
        },
    );
    deliver(
        &shop,
        &Address {
            city: "Faro".to_string(),
            distance_km: 550,
        },
    );
}
```

It prints:

What `ch17_a_quote_can_fail` prints, recorded in [`ch17_a_quote_can_fail.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch17_a_quote_can_fail.txt)

```text
booked, shipping to Porto: 600 cents
snapfit could not build the field `quote` of `ShopContainer`
because we don't deliver to Faro yet
offer pickup in the shop instead of Faro
```

The error is the `snapfit::BuildError` of Chapter 15, and it names the field that failed, `quote`, not the delivery we asked for, because that is where the problem is. Its `source()` is our own `OutsideDeliveryArea`, kept whole. When we want it back, `downcast` hands it over by value, or gives the `BuildError` back when the error is something else. An error that was only a `String`, as Chapter 15 allows, can't be taken back this way: its words stay in the `source()`.

Notice what didn't change: the shop is still built with `ShopContainer::new()`. A transient is never built while the container is, so a transient that can fail can't make the container fail. Only a fallible singleton turns `new()` into `try_new()`.

The other side of that is worth saying plainly: a quote that can't be made is found when someone asks for one, not when the shop opens. A `new()` that succeeds promises nothing about the next quote. Most of the time that's exactly right, since whether a quote can be made depends on the address the customer brings. But when something must be checked before the shop opens its doors, such as reading the shop's configuration, which every quote needs, the check belongs to a singleton. That can be the configuration itself, read by a constructor that returns a `Result` and marked `fallible = true`, the way [Chapter 15](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/15-when-building-can-fail.md) marks its database. Or it can be a fallible singleton whose constructor calls a provider's `get` once, with a context it chooses, such as the shop's own address, then drops the value and returns any error. Either one turns `new()` into `try_new()`, so the shop fails before it opens instead of in front of its first customer.

A quote that has to ask a carrier over the network has to wait as well as maybe fail. A getter can do both, as [Chapter 20](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/20-fresh-values-that-wait.md) shows.

### Naming the error

`downcast` works, but look at what our `deliver` had to write: a second `match`, and a branch for "something else went wrong" that we hope never runs. Worse, if someone later adds another field that can fail to the delivery's chain, that branch quietly starts catching its errors, and the customer reads "something else went wrong" instead of a sentence about what actually happened. Nothing tells us to write a better one.

A transient can name its error type instead, with `error = <Type>` beside `fallible = true`. What builds it then returns that very type, so the factory returns `Result<ShippingQuote, OutsideDeliveryArea>`, with no `Box`:

Rust, from the program [`ch17_naming_the_error`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_naming_the_error.rs)

```rust
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, fallible = true, error = OutsideDeliveryArea, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,
}

impl ShopContainerFactories for ShopContainer {
    fn build_quote(
        inputs: ShopContainerQuoteInputs<'_>,
    ) -> Result<ShippingQuote, OutsideDeliveryArea> {
        let address = inputs.context;
        if address.distance_km > DELIVERY_AREA_KM {
            return Err(OutsideDeliveryArea {
                city: address.city.clone(),
            });
        }
        let cents = inputs.config.cents_per_km * address.distance_km;
        Ok(ShippingQuote::new(&address.city, cents))
    }
}
```

Now `try_get_delivery` returns an error enum the container writes, `ShopContainerDeliveryError`, named after the container and the field we asked for. It has one variant for every field of the delivery's chain that can fail, named after that field, holding that field's own error. Here that is one variant, `Quote`, holding an `OutsideDeliveryArea`, and `match` sees every case:

Rust, from the program [`ch17_naming_the_error`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/examples/ch17_naming_the_error.rs)

```rust
fn deliver(shop: &ShopContainer, address: &Address) {
    match shop.try_get_delivery(address) {
        Ok(delivery) => println!("{}", delivery.book()),
        Err(ShopContainerDeliveryError::Quote(outside)) => {
            println!("{outside}; offer pickup in the shop instead")
        }
    }
}

fn main() {
    let shop = ShopContainer::new();
    deliver(
        &shop,
        &Address {
            city: "Porto".to_string(),
            distance_km: 40,
        },
    );
    deliver(
        &shop,
        &Address {
            city: "Faro".to_string(),
            distance_km: 550,
        },
    );
}
```

It prints:

What `ch17_naming_the_error` prints, recorded in [`ch17_naming_the_error.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/expected/ch17_naming_the_error.txt)

```text
booked, shipping to Porto: 600 cents
we don't deliver to Faro yet; offer pickup in the shop instead
```

The enum is an enum even with one variant, and that's the point. If a field that can fail joins the chain later, the enum gains a variant, or, if that field names no `error`, the getter returns `BuildError` instead; either way our exhaustive `match` stops compiling until we say what the customer should read for it. The compiler keeps the list of failures and our handling of them in step, the way it does for any enum of our own.

The enum is still an error: it implements `Display` and `Error`, its `source()` is the variant's own error, and `?` turns it into a `snapfit::BuildError` for code that doesn't care which field failed. A transient gets the enum only when every field of its chain that can fail names its `error`; if any of them doesn't, its getter returns `BuildError`, as before. The error a field names must be an `Error` that is `Send`, `Sync` and `'static`, so a `String` or an `anyhow::Error` can't be named; such a field leaves `error` out. Only a transient can name its error: a singleton can't, and `try_new()` still returns a `BuildError`.

## What the compiler checks

A context is checked while the program compiles, at the field that declares it:

1. **Only a transient takes one.** A singleton is built once, when the container is, with no caller to bring a context.
2. **A borrow is shared, never exclusive.** A borrowed context may be passed to several dependencies, so it can't be a `&mut` reference.
3. **One type, written in full.** A context names a type the container can write, and a field has one. `impl Trait`, `_`, `Self` or a type macro in a context, and a context given twice, are refused at the field: `Self` would mean the container in its getter but another type in its provider, and a macro could hide a `&mut` or a lifetime the compiler would then meet only in code we never wrote.
4. **One lifetime at most.** A borrowed context may leave its lifetime out, or write `'_` or `'static`, but not name another. Only its outer reference may leave its lifetime out or write `'_`: `&&Address` is refused, and so is `Order<'_>` for a type of ours that borrows, while the lifetimes inside a function type, such as `Fn(&str)`, belong to that type and are fine. A value of a named type can't keep the borrow, either: what it needs from a borrowed context, it copies or clones, as `ShippingQuote::new` copies the city. One kind of value may keep it. A transient built by a factory can be typed `impl Trait`, such as `impl Display`: the field says only that the value can be printed, and the compiler still knows its one real type. Such a value may hold on to the borrow, so the caller keeps the context, and the container or provider the value came from, for as long as it uses the value.

Here is the second rule at work, on a quote that asks to borrow the address exclusively:

Rust, the program [`ch17_mutable_context`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/compile-errors/ch17_mutable_context.rs). **Does not compile**

```rust
//! Chapter 17: a context borrowed with &mut, which the container refuses.

use snapfit::container;

pub struct Address {
    pub city: String,
}

pub struct ShippingQuote;

impl ShippingQuote {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct ShopContainer {
    #[transient(context = &mut Address)]
    quote: ShippingQuote,
}

fn main() {}
```

What the compiler says about `ch17_mutable_context`, recorded in [`ch17_mutable_context.txt`](https://github.com/marlon-sousa/snapfit-rs/blob/v0.5.0/book/compile-errors/ch17_mutable_context.txt)

```text
error: field 'quote' takes the context '&mut Address', a &mut reference, which can be neither shared among its dependencies nor cloned for them; borrow it with &, such as context = &Address, or take it owned
  --> book/compile-errors/ch17_mutable_context.rs:19:5
   |
19 |     #[transient(context = &mut Address)]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Borrowing it with `&`, as our quote does, fixes it. If the quote really needs to change the address, it takes it owned, with `context = Address`, and the caller gives it up.

## Which problem this solves

1. **Mixed responsibilities** ([Chapter 1](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/01-a-service-that-builds-its-own-dependencies.md)): the till brings only the address; how a quote is priced from the shop's configuration stays in the quote's factory, and the till never sees the price per kilometre.
2. **Ordering by hand** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): a delivery passes its address on to the quote it needs, so the caller never builds the quote first to hand it over.
3. **An invisible graph** ([Chapter 3](https://marlon-sousa.github.io/snapfit-rs/book/v0.5.0/03-who-builds-everything.md)): which components need a value from their caller, which can fail, and with which error, is written on their fields, next to everything else they need.

## Remember

1. `context = <Type>` on a transient makes its getter, and its provider's `get`, take one value of that type; a borrowed context, such as `&Address`, stays with the caller, and an owned one is moved in.
2. A transient built by a factory receives its context in its inputs, as `context`; a transient built any other way only passes it on, to the transients in its `deps` that take the same context type.
3. A field that can't supply a transient's context, such as a singleton, a transient with no context or another one, or a transient's factory, receives that transient's provider, and gives the context to its `get`.
4. A transient marked `fallible = true`, and every transient built from a fresh value of one, has `try_get_<field>()` instead of `get_<field>()`; it returns a `snapfit::BuildError` naming the field that failed, and `downcast` takes that field's own error back, when it is an error type.
5. With `error = <Type>` on every field of its chain that can fail, a transient's `try_get_<field>()` returns `<Container><Field>Error` instead, an enum with one variant per failing field, which a `match` must handle in full.
6. A transient that can fail never makes the container fail: `new()` stays `new()`, and its failure shows when a value is asked for. A check that must run before the container is ready belongs to a fallible singleton.
7. A context can't be `&mut`, can't be given to a singleton, and can't name a lifetime other than `'static`; only its outer reference may leave its lifetime out or write `'_`, outside a function type such as `Fn(&str)`.
