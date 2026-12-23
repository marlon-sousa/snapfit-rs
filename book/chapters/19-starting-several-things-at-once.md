# Starting several things at once

In [Chapter 18](18-waiting-while-the-shop-starts.md), our shop learned to wait while it starts. It waits patiently, one thing at a time: first the database, then Stripe, then the mail server. But none of those three needs the others. While the database is still connecting, Stripe could already be signing us in. Let's watch the time that costs us, and then let the container wait for several things at once.

## Waiting in turn

Here are the same three services, each taking a different time to answer. The database is the slowest. Our stand-in for the network also keeps count, so that we can ask afterwards whether every trip had started before the first one ended:

```example
name: ch19_several_at_once
region: network
```

```example
name: ch19_several_at_once
region: services
```

And here is the container we know from Chapter 18:

```example
name: ch19_several_at_once
region: in_turn
```

Its `new().await` builds one singleton after another. Each async field is awaited to the end before the next one starts, so the first trip is already over when the second one begins. The output below shows it, in its first line.

That's safe, and easy to follow, but slow. The shop takes as long to start as all three trips added together, although most of that time is spent with every service just waiting for an answer.

Think of cooking dinner. You could boil the pasta, then make the sauce, then roast the vegetables, each from start to finish. Or, while the water heats, you could chop the onions, and while the oven roasts, stir the sauce. You still have two hands. You just stop standing in front of a pot that doesn't need you.

## Starting what is ready

One setting does that:

```example
name: ch19_several_at_once
region: at_once
```

With `concurrent_build = true`, each singleton starts being built as soon as the singletons it needs are built. `db`, `payments` and `mailer` all need only `config`, so all three start as soon as `config` is ready. `orders` needs all three, so it waits for the last one.

Let's start both shops:

```example
name: ch19_several_at_once
region: run
```

It prints:

```output
name: ch19_several_at_once
```

This time, all three trips were under way before the first one ended, and the shop opened sooner. It now takes about as long to start as its slowest trip, instead of all three added together. Which of the three starts first isn't something to rely on: `snapfit` only promises that each one starts once what it needs is ready.

This is the *concurrent* of [Chapter 18](18-waiting-while-the-shop-starts.md), not the *parallel*. The three builds share one task, the one that awaits `new()`, and take turns on its thread whenever one of them waits. `snapfit` starts no threads, which would need a runtime, so it works the same way on whichever runtime you use. For services that spend their start waiting on the network, taking turns is all that's needed.

The setting changes only *when* each singleton is built. The container holds the same singletons, its getters return the same things, and its types don't change. Without the setting, or with `concurrent_build = false`, the build stays one after another, as before.

## When one of them fails

Starting several things at once raises a question that waiting in turn never had to answer. What if one of them fails while another is still running?

Here Stripe refuses to sign us in, quickly, while the database is still connecting. The database says when its connection is closed, so we can see what happens to it:

```example
name: ch19_the_first_failure
region: services
```

The container is async and fallible through its `field_defaults`, as in Chapter 18, and builds concurrently:

```example
name: ch19_the_first_failure
region: container
```

Let's try to open it:

```example
name: ch19_the_first_failure
region: run
```

It prints:

```output
name: ch19_the_first_failure
```

Here's what happened, in order:

1. **Both trips started together.** The database and Stripe each need only `config`, so both were under way when Stripe, the quicker one, answered.
2. **Stripe failed first.** From then on, no new build started. The order service needs Stripe, so it is never built. Its "ready" line never appears.
3. **The database was left to finish.** It was already connecting, so the container let it complete, instead of dropping it halfway through.
4. **Everything built was dropped whole.** The database connected, and its connection was closed properly, because the shop wasn't going to open.
5. **`try_new()` returned the first failure,** a `BuildError` naming `payments`, with Stripe's own error kept whole, as in [Chapter 15](15-when-building-can-fail.md).

Why let the database finish instead of stopping it at once? Stopping a future in the middle of its `.await` drops it right there, halfway through whatever it was doing, such as a handshake with a server. After a failure, `snapfit` never does that to a build. Every build then either runs to its end or never starts, so a failure next door never leaves a service half open. The price is time: a shop that fails takes as long to give up as the slowest build that was already running.

Two things still stop a build in the middle. If another build panics, the panic reaches whoever called `new()` or `try_new()`, and the builds still running are dropped. And if the caller gives up waiting, for example because a timeout ran out, every running build stops at the `.await` it was waiting on, as in [Chapter 18](18-waiting-while-the-shop-starts.md).

## What sharing asks for

When builds run one after another, each singleton is handed to the next build and that's that. When they run at once, the builds that need the same singleton share it while they all wait. Here, three builds share `config`.

That matters when you hand the future of `new()` to a `spawn`, which may move it to another thread, as Chapter 18 described. A future that may move between threads must be `Send`. Under `concurrent_build = true`, that also needs every singleton that another singleton depends on, directly or through a transient's provider, to be `Sync`, which means it can be read from several threads at once. Most types are, including every type in our shop. The compiler checks it at the `spawn`, and names the type that isn't.

## What the compiler checks

1. **`concurrent_build` takes a value,** `true` or `false`, as `fallible` does.
2. **It needs something to wait for.** `concurrent_build = true` on a container with no async field is refused at the setting, because there is nothing to build concurrently. `concurrent_build = false` is accepted on any container.

## Which problem this solves

1. **Ordering by hand** ([Chapter 3](03-who-builds-everything.md)): starting independent components together by hand means grouping them into a `join!` yourself, and regrouping them every time a dependency changes. The container works out which builds can overlap from `deps`, and handles the failure of any of them.
2. **An invisible graph** ([Chapter 3](03-who-builds-everything.md)): which components start together follows from what each one needs, which is written on the container.

## Remember

1. `#[container(concurrent_build = true)]` starts each singleton as soon as the singletons it needs are built, and does the same for the fresh async values of a transient's getter ([Chapter 20](20-fresh-values-that-wait.md)); it is off by default, and the build then goes one after another.
2. The builds take turns on one task: they are concurrent, not parallel, and need no runtime of their own.
3. After the first failure, no new build starts, builds already running finish, everything built is dropped, and `try_new()` returns that first failure.
4. The setting changes only when things are built, never what the container holds or what its getters return.
5. A concurrent build's future is `Send` only when the singletons it shares are also `Sync`.
6. `concurrent_build = true` is refused on a container with nothing async.
