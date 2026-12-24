# Mistakes caught by the compiler

Everybody mistypes a name now and then, and sooner or later someone wires two services that need each other. The question is when you find out. With the service locator of [Chapter 3](03-who-builds-everything.md), you found out only when the program asked for the component. Let's make some mistakes on purpose and see when `snapfit` tells us.

Think of a building inspector who checks the plans before anyone moves in, rather than waiting for a wall to fall down.

## A name that doesn't exist

Say `db` lists `deps = [confog]` instead of `config`. The build stops, and the message lists the names the container does know:

```compile-error
name: ch21_unknown_dependency
```

## Two components that need each other

Now `orders` needs `inventory`, and `inventory` needs `orders`. Neither can be built first. This circle is what the compiler calls a dependency cycle. The message describes it in a sentence, and points at the first field in it:

```compile-error
name: ch21_dependency_cycle
```

## A component that needs itself

The smallest circle there is: `ledger` lists itself in `deps = [ledger]`:

```compile-error
name: ch21_self_dependency_cycle
```

## A constructor name in quotes

`build = constructor(<fn>)` takes the function's name as Rust, not as text. If you write it in quotes, the message shows you what to write instead:

```compile-error
name: ch21_quoted_constructor
```

## A setting in the wrong place

`leaf_build` is about the whole container, so it's tempting to write it straight on `#[container]`. But it's one of the defaults of a container's fields: it says how the container builds its leaves, the fields that need nothing and say nothing about how they are built. So it goes inside `field_defaults(...)`, as `field_defaults(leaf_build = default)`, which [Chapter 7](07-wiring-dependencies-and-constructors.md) shows. Written on `#[container]` itself, it is refused at the setting, because the container has no setting of that name:

```compile-error
name: ch21_leaf_build_on_the_container
```

The message lists the settings a container does have, and `field_defaults` among them is the one that holds `leaf_build`. A misspelt setting gets the same kind of message, and when the name you wrote is close to a real one, `snapfit` guesses: write `bulid` on a field, and it asks whether you meant `build`.

## A setting without its value

`async` takes a value, `true` or `false`, as `fallible` does, so that a field says what it is either way. Written alone, it is refused, and the message says what to write:

```compile-error
name: ch21_bare_async
```

## Nothing to build concurrently

`concurrent_build = true` lets a container's async fields wait together, as [Chapter 19](19-starting-several-things-at-once.md) shows. On a container where nothing waits, it would do nothing, so it is refused rather than quietly ignored:

```compile-error
name: ch21_nothing_to_build_concurrently
```

## A field that waits without saying so

Say the database's `connect` has become an `async fn`, like the ones in [Chapter 18](18-waiting-while-the-shop-starts.md), but the field still reads `#[singleton(build = constructor(connect))]`. `snapfit` can't see inside `connect`, so it calls it the way it calls any constructor and hands the result to the field. But calling an `async fn` doesn't give us a `Database`. It gives us a future, a promise of a `Database` that arrives once someone awaits it. The compiler notices the mismatch, and points at the field's type:

```compile-error
name: ch21_async_fn_without_async
```

"Found future" is the clue: the container was handed a promise of a database where it expected the database itself. The fix is to tell `snapfit` that the field waits, with `async = true` on the field, or, when most of the container's fields wait, with `field_defaults(async = true)` on the container, as [Chapter 18](18-waiting-while-the-shop-starts.md) shows. The same goes for a type whose `new` is an `async fn`, a builder whose finish is `async`, and a factory method written as an `async fn`: each field they build says `async = true`.

Sometimes the compiler adds a suggestion of its own: "consider `await`ing on the `Future`", with `.await` written right after the field's type, as in `db: Database.await`. Older compilers offer it, even when the code around the field already waits, such as for a singleton of a container that waits for another singleton; a recent one keeps it to itself. It's a fair guess for ordinary code, but a field's type is no place to await anything, so let's not follow it here. The fix is still `async = true`.

## A singleton that wants a transient's value

This one is easy to run into when we start using transients. Our till prints the time on every receipt, so we give the shop a `Clock` that reads the time when it's built. Every receipt needs a new reading, so `clock` is a `#[transient]`. The till lists it in its `deps`, and its `new` asks for a `Clock`, the way it would ask for anything else. That looks right, but the build stops, and the compiler points at the clock's type:

```compile-error
name: ch21_singleton_takes_a_transients_value
```

"Expected `Clock`" is what the till's `new` asks for, and "found `ShopClockProvider`" is what the container gives it. The till is a singleton, built once, so a clock handed to it would show the time the shop opened on every receipt of the day. That's why the container hands a singleton the transient's provider instead, as [Chapter 16](16-a-fresh-value-for-every-use.md) shows: not one reading of the time, but a way to take a new one.

Further down, the message also points at `Till`, in the container, with "arguments to this function are incorrect". That's the component to change, because its `new` is the one asking for a `Clock`.

The container is fine as it is. Let `Till::new` take a `ShopClockProvider`, keep it in the struct in place of the `Clock`, and call its `get()` for each receipt. Each call builds a new `Clock`, with the time of that moment. If you'd rather the till didn't name a type the container writes, [Chapter 16](16-a-fresh-value-for-every-use.md) ends with a till that takes any function making the value instead. A factory in the container then makes that function from the provider.

## Several mistakes at once

`snapfit` doesn't stop at the first problem. Every unknown name and every circle is its own error, at its own field, in the same `cargo build`, so you can fix them all in one go. Here `db` names a field that doesn't exist, and `orders` and `stock` need each other:

```compile-error
name: ch21_several_mistakes
```

## A tuple struct

`snapfit` knows components by their field names, and uses those names for the getters. A tuple struct has no field names, so it is refused:

```compile-error
name: ch21_tuple_struct_container
```

## How the checks run

1. **First, `snapfit` reads the struct.** When the compiler expands `#[container]`, `snapfit` reads every field and its attribute. A field it can't read, such as one whose constructor name is in quotes, is reported at that field.
2. **Then it checks the graph.** It visits the fields in the order you declared them, and orders each one after the fields it needs. On the way, it reports every name in `deps` that isn't a field, and every circle, told from the first field of that circle you declared.
3. **Then it reports.** Each problem becomes its own error: a sentence that points at what it is about. That is the field, its attribute or one of its settings; a setting of the container, or an attribute under it, such as `static_dispatch_for`; or, when nothing smaller is to blame, the container's name. All the fields it can't read are reported together, and the graph is checked once every field can be read; then all the problems in the graph are reported together. `new()` or `try_new()`, and the getters, are generated only once every problem is fixed.

## Which problem this solves

1. **Run-time failures** ([Chapter 3](03-who-builds-everything.md)): a dependency that doesn't exist, a circle, a constructor name that can't be read, or a setting that is misplaced, missing its value or has nothing to do stops `cargo build`, with an error at the field or the setting. The program never starts with a broken graph.
2. **Sharing by convention** ([Chapter 3](03-who-builds-everything.md)): once a field says `#[transient]`, a singleton can't be handed one of its values to keep by accident. If the singleton's `new` asks for the value itself, the build stops, rather than quietly sharing one value with everybody.

## Remember

1. When `snapfit` reports an unknown dependency, look at the list of field names at the end of the message.
2. To break a circle, move the logic both services share into a third plain struct, and let both depend on it.
3. Fix the errors in any order: each one is about its own field, or about the container. After you fix a field `snapfit` couldn't read, the next build may report problems in the graph that it couldn't check before.
4. "Found future" at a field means that what builds it waits: the field needs `async = true`, not the `.await` the compiler may suggest.
5. "Found" a type whose name ends in `Provider` means that a component, usually a singleton, asked for a transient's value where the container passes its provider: take the provider instead, and call `get()` whenever you need a fresh value.
