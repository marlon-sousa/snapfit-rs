# A fresh value for every use

Every component we have wired so far has been built once, when the container is built, and handed to everyone who asks for it. That is exactly right for a configuration, a database pool or a payment gateway. But our shop is about to get something that must never be shared: the customer's cart. Let's see what goes wrong when we wire it like everything else, and then teach the container to build a new one whenever someone asks.

## One cart for everyone

A cart belongs to one customer. It has a number of its own, taken from a counter when the cart is made, and the items that customer puts in it. Since we're about to share it through an `Arc`, which lets everyone read the cart but not change it, its list sits behind a lock:

```example
name: ch16_one_cart_for_everyone
region: cart
```

Let's wire it the way we know, as a singleton that needs the configuration. It's an `Arc<Cart>`, like the configuration, so that everyone who asks for it gets that one cart:

```example
name: ch16_one_cart_for_everyone
region: container
```

Ana and Bruno arrive, each asks the shop for a cart, and each puts something in it:

```example
name: ch16_one_cart_for_everyone
region: run
```

It prints:

```output
name: ch16_one_cart_for_everyone
```

Ana and Bruno are filling the same cart: number 1, with the teapot and the novel in it. The container built one cart when the shop opened, and `get_cart()` handed each customer a clone of the `Arc`, which points to that one cart, as `Arc::ptr_eq` shows. When Ana pays, she pays for Bruno's novel too. Leaving out the `Arc` wouldn't help: a singleton's getter hands out a clone of what the container built, so a plain `Cart` field would have to be `Clone`, and would then give each customer a copy of cart number 1, two carts with one number.

This is the problem [Chapter 3](03-who-builds-everything.md) called **Sharing by convention**. A singleton was the only kind of field we had, so the container did what it does for every singleton: it built one cart and shared it.

## How often a component is built

Before we fix the cart, let's name what went wrong. Every component a container wires has a **lifecycle**: how often the container builds it, and who shares the value it built. Other dependency injection tools call the same idea a lifetime, a scope or an injection mode; we say lifecycle, so as not to mix it up with Rust's own lifetimes, such as `'a`. Three lifecycles come up again and again:

1. **Singleton.** Built once, when the container is built, kept for as long as the container lives, and handed to everyone who asks for it: as that one value when it is an `Arc` or shares its insides, and as a copy otherwise. That's our configuration, our database pool and our payment gateway, which every service should see the same. It's the lifecycle we have used since [Chapter 5](05-installing-and-first-singleton.md).
2. **Transient.** Built anew every time someone asks for it, and owned by whoever asked. Nobody else ever sees that value. That's what a cart should be.
3. **Scoped.** Built once for a piece of work, such as one web request, and shared by everyone taking part in that piece of work, but never between two pieces of work. `snapfit` doesn't offer scoped components.

So the question to ask about every component is: who should see the same value? Everyone means a singleton, held in an `Arc`, or in a type that shares its insides, such as a pool, so that every clone is that one value. Only the one who asked means a transient. Our cart got the wrong answer, because a singleton was the only lifecycle we knew how to write.

## A cart for each customer

Think of the baskets at the entrance of a supermarket. Nobody hands the first customer of the day a basket and asks everyone else to share it. There is a stack of baskets by the door, and every customer takes a new one.

A field says that it is that kind of component with `#[transient]`, instead of `#[singleton]`. Each customer now gets a cart of their own, so the cart needs no lock, and `add` can take `&mut self`:

```example
name: ch16_a_cart_for_each_customer
region: cart
```

Here is the container. Only `cart` changed: its attribute, and its type, the cart itself rather than an `Arc` to share:

```example
name: ch16_a_cart_for_each_customer
region: container
```

Let's welcome Ana and Bruno again:

```example
name: ch16_a_cart_for_each_customer
region: run
```

It prints:

```output
name: ch16_a_cart_for_each_customer
```

Now every call to `get_cart()` builds a new cart, with a number of its own. Three things happened:

1. **The getter builds the value.** `get_cart()` takes a clone of the singleton `config` and calls `Cart::new` with it, on every call, and hands the cart over. Nothing is cloned from a cart kept somewhere, which is why `Cart` doesn't need to be `Clone`.
2. **The singletons are still shared.** Both carts hold the same `ShopConfig`, as `Arc::ptr_eq` shows. A transient is made fresh, but what it needs from the singletons is the shop's one copy.
3. **The container keeps no cart.** A transient field is left out of the container's struct, so `ShopContainer` is as big as its one singleton, `config`, and no bigger.

A transient is built every way a singleton is. Its type's `new`, `build = default`, `build = constructor(<fn>)`, a builder, a factory, `field_defaults(leaf_build = ...)`, `implementation` and static dispatch ([Chapter 13](13-static-dispatch.md)) all work on it, and the container calls them again for every value.

### A transient that needs a transient

Time to pay. A careful shop sends the payment gateway an **idempotency key** with every attempt at charging a card: a value that tells the gateway which attempt a request belongs to. When the network drops a reply and the attempt sends its request again, it keeps its key, and the gateway sees the same key and charges once. A new attempt, such as the next order, or paying again after the card was declined, needs a new key, or the gateway would answer it with the first attempt's result, or refuse it, and charge nothing. So every attempt needs a key of its own, never shared: that's a transient. A real key is a random value, such as a UUID, so that it never repeats, even after the shop restarts; ours counts from 1, so that the output is the same on every run:

```example
name: ch16_a_key_for_each_attempt
region: key
```

An attempt at paying, a `PaymentAttempt`, needs the gateway, which the whole shop shares, and a key of its own:

```example
name: ch16_a_key_for_each_attempt
region: attempt
```

An attempt is made for one payment, so it is a transient too. It lists the singleton `gateway` and the transient `key` in its `deps`, and the key is built by its `next` constructor:

```example
name: ch16_a_key_for_each_attempt
region: container
```

Let's pay twice:

```example
name: ch16_a_key_for_each_attempt
region: run
```

It prints:

```output
name: ch16_a_key_for_each_attempt
```

Both attempts went through the same gateway, but each with a key of its own, numbers 1 and 2. A transient that lists another transient, as the attempt lists the key, receives a fresh value of it, built for it alone, every time the container builds the transient itself. The one exception is a transient that can't supply the value another transient needs from its caller, its context, which we'll meet in [Chapter 17](17-values-only-the-caller-knows.md); it receives the provider instead.

## A till that serves many customers

Our shop now has a till. The till is opened once, when the shop opens, and stays there all day, so it is a singleton. But it serves many customers, and every customer needs a new cart. What should the till receive?

It can't receive a cart. A singleton is built once, so a cart built for it would be built once too, when the shop opens, and the till would hand that one cart to every customer: the same problem we just solved, hidden one level down. So the container never gives a singleton a transient's value. It gives it something better: the transient's **provider**, an object that makes a new cart every time we call its `get()`. Back at the supermarket, the till doesn't keep one basket; it keeps the stack.

Here is the till. It takes the provider of `cart` in its constructor, and asks it for a new cart for every customer it serves:

```example
name: ch16_providers
region: till
```

The container writes the provider's type for every transient, and names it after the container and the field: the provider of `cart` in `ShopContainer` is `ShopContainerCartProvider`. In the container, the till lists `cart` in its `deps`, exactly as before; because the till is a singleton, the container passes it the provider instead of a value:

```example
name: ch16_providers
region: container
```

Ana and Bruno go to the till:

```example
name: ch16_providers
region: run
```

The program prints four lines; we'll come to the last one in a moment:

```output
name: ch16_providers
```

In the first two lines, each customer gets a new cart, numbers 1 and 2, from a till that was built only once. Notice what didn't happen, too: no cart was built when the shop opened. A provider builds its first cart when someone first calls `get()`.

The third line is the till printed with `{:?}`. A provider prints only its name, `ShopContainerCartProvider { .. }`, so a service that holds one can derive `Debug`, as `Till` does.

### What a provider holds

A provider doesn't borrow the container. It holds its own clones of the singletons it needs to build a cart, here the configuration. That has two consequences:

1. **It can go anywhere.** A provider is `Clone`, and it lives as long as you keep it, not as long as the container. When the singletons it holds can be sent to another thread, so can the provider.
2. **It is ready while the container is being built.** The container builds `config` first, then the till with a provider that holds `config`. A singleton that takes a provider is always built after the singletons that provider holds, and a provider that would lead back to the singleton taking it is a cycle, refused while compiling like any other cycle ([Chapter 21](21-mistakes-caught-by-the-compiler.md)).

### A provider from the container

Code outside the container can ask for a provider too. For every transient, the container has a `get_<field>_provider()` method. Here, the shop takes a web order on a thread of its own:

```example
name: ch16_providers
region: thread
```

The last line of the output above is that web order's cart, number 3, built on the other thread from the same provider. Code that only needs carts can be handed the provider, and never sees the rest of the container.

A transient whose value has to wait for something, such as an answer over the network, has a getter and a provider's `get` that are awaited; [Chapter 20](20-fresh-values-that-wait.md) shows how.

## A till that doesn't know the container

There's one thing we gave up. `Till` names `ShopContainerCartProvider`, a type the container writes. In [Chapter 6](06-pure-domain-types.md), we kept our services free of anything `snapfit` writes, so that they could be built in a test, or in another program, without the container. The till can't be built without a `ShopContainer` any more.

If that matters for a service, it can ask for what it really needs: some way to make a cart. Here the till takes any function that returns a `Cart`:

```example
name: ch16_till_without_provider
region: till
```

Now the container has to turn the provider into such a function, and turning one thing into another is the job of a factory ([Chapter 10](10-passing-dependencies-by-name.md)). A singleton's factory receives the providers of the transients it lists in its inputs, the same way the singleton itself would:

```example
name: ch16_till_without_provider
region: container
```

The till works as before:

```example
name: ch16_till_without_provider
region: run
```

It prints:

```output
name: ch16_till_without_provider
```

And a test can build the till on its own, with a function of its choosing that makes carts:

```example
name: ch16_till_without_provider
region: test
```

Which form to choose is a question of taste and of how far the service travels. Taking the provider is shorter, and fine for a service that lives in the same crate as its container. Taking a function keeps the service as plain as the rest of the shop, for the price of a factory.

## Which problem this solves

1. **Sharing by convention** ([Chapter 3](03-who-builds-everything.md)): whether a component is shared or made for each use is written on its field, `#[singleton]` or `#[transient]`, and a singleton that needs a transient receives its provider, so it can never keep one value by accident.
2. **Hidden dependencies** ([Chapter 3](03-who-builds-everything.md)): a service that needs new values over time receives the provider of exactly one transient, not the container, so it still says what it needs and can't ask for anything else.
3. **Hard to test** ([Chapter 1](01-a-service-that-builds-its-own-dependencies.md)): a service that makes values over time can take a plain function, which a test writes in one line, instead of a provider that only the container builds.

## Remember

1. Every component has a lifecycle: a singleton is built once, and everyone who asks shares that one value when it is an `Arc` or a type that shares its insides, or gets a copy of it otherwise; a transient is built for every use and owned by whoever asked.
2. A `#[transient]` field is built anew on every `get_<field>()`, from clones of the singletons it needs; it is left out of the container's struct, and its type doesn't need to be `Clone`.
3. A transient is built every way a singleton is: `new`, `build = default`, `build = constructor(<fn>)`, a builder, a factory, `field_defaults(leaf_build = ...)`, `implementation` and static dispatch.
4. A transient that lists another transient receives a fresh value of it, unless it can't supply that transient's context ([Chapter 17](17-values-only-the-caller-knows.md)); a singleton that lists a transient, and a singleton's factory, receive its provider instead.
5. The provider of `cart` in `ShopContainer` is `ShopContainerCartProvider`; its `get()` builds a new value, and `get_cart_provider()` hands one to code outside the container.
6. A provider holds clones of the singletons it needs, not a borrow of the container, so it can be cloned, kept and sent to another thread when those singletons can.
7. A service that shouldn't name the container's types can take a function instead, which a factory makes from the provider.
