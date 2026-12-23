# `snapfit` — Specification & Architecture Document

> **Zero-Cost, Compile-Time Verified, Pure-Rust Dependency Injection Framework**

---

## 0. What ships in each version

This document describes the full design. Only part of it ships as a stable API, from the version the table below gives for each capability; the rest is not implemented yet. An API whose shape is not settled ships behind the `unstable` Cargo feature; from 0.5.0, none does. Using a planned feature, or an unstable one without the feature, is a compile error that names the feature.

| Capability | Status | Where it is specified |
| :--- | :--- | :--- |
| `#[container]` with `#[singleton]` fields | Stable | §2, §3, §4 |
| `deps = [...]` named edges, multiple instances of one type | Stable | §2, §5.A |
| `build = default` and `build = constructor(<fn>)` (a bare function name, `build = constructor(connect)`) | Stable | §5.A |
| `leaf_build` for fields with no `deps`, written `#[container(leaf_build = ...)]` until 0.4.0 and `#[container(field_defaults(leaf_build = ...))]` from 0.5.0 | Stable | §2, §5 |
| Container-wide field defaults: `#[container(field_defaults(...))]` with `leaf_build`, `async` and `fallible` | Not in 0.4.0; stable from 0.5.0 | §2 |
| Factories: `build = factory` and the generated `<ContainerName>Factories` trait | Stable | §5.B |
| Builders: `build = builder`, dependency labels and `builder(start = ..., finish = ...)` | Stable | §5.C |
| Compile-time missing-dependency and cycle detection | Stable | §6 |
| `Container` trait, `new()`, `Default` | Stable | §2 |
| Fallible fields: `fallible = true`, `try_new()`, the `FallibleContainer` trait and `BuildError` | Not in 0.1.0; stable from 0.2.0 | §5.D |
| Fields typed as their trait: `implementation = <Type>` on an `Arc<dyn Trait>` field | Not in 0.1.0; stable from 0.2.0 | §5.E |
| Async fields: `async = true`, the async `new()` and `try_new()`, the `AsyncContainer` and `AsyncFallibleContainer` traits | Unstable in 0.1.0 to 0.4.0, as `mode = "async"` and `init()`; stable from 0.5.0 | §8 |
| Async transients and their providers, async factories and async builders | Not in 0.4.0; stable from 0.5.0 | §4.E, §5.B, §5.C |
| `#[transient]` dependencies | Unstable in 0.1.0 to 0.3.0; stable from 0.4.0 | §4.A |
| Providers (`<ContainerName><Field>Provider`, `get_<field>_provider()`), contexts (`context = <Type>`), transients that can fail (`try_get_<field>()`, `error = <Type>`) and `BuildError::downcast` | Not in 0.3.0; stable from 0.4.0 | §4.B to §4.D |
| Concurrent builds: `#[container(concurrent_build = true)]` | Not in 0.4.0; stable from 0.5.0 | §8 |
| Static dispatch of a trait of another crate (`remote = <path>`) | Planned | §7 |
| Static dispatch: `#[snapfit::static_dispatch]` on a trait, `static_dispatch_for` and `extend_static_dispatch` on a container | Not in 0.2.0; stable from 0.3.0 | §7 |
| `crate = <path>` on `#[container]` and `#[snapfit::static_dispatch]`, for snapfit under another name | Not in 0.2.0; stable from 0.3.0 | §2, §7 |
| Test overrides (`builder().with_*()` / `fork_with()`) | Planned | §9 |
| Child containers (`parent = ...`, `parent(dep)`) | Planned | §10 |
| Introspection (`introspection = true`, `dependency_graph()`) | Planned | §12 |
| `#[external]` inputs and `before_init` computed fields | Planned | §2 |

Each unstable and planned capability has an [open issue labelled `feature`](https://github.com/marlon-sousa/snapfit-rs/issues?q=is%3Aissue%20is%3Aopen%20label%3Afeature), which holds what is decided about it and what it must not break.

Enabling the feature is written:

```toml
[dependencies]
snapfit = { version = "0.5", features = ["unstable"] }
```

From 0.5.0, which stabilises async, the `unstable` feature enables nothing. It stays, so that a `Cargo.toml` that asks for it keeps building, and so that the next API whose shape is not settled has a place ([#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)).

### Supported Rust version and editions

snapfit needs Rust 1.85.0 or newer. The crate that uses it can be of edition 2021 or 2024, and every stable capability works in both, except where this document names an edition; nothing is promised for a crate of an edition before 2021 ([#373](https://github.com/marlon-sousa/snapfit-rs/issues/373)).

### Removed from the 0.1.0 runtime crate (to restore later)

These items existed before 0.1.0 but nothing generated or used them, so they were removed rather than shipped as unused public API. Each one comes back with the feature that needs it:

* **`AsyncContainer` trait**: the removed trait, whose `init()` returned `impl Future<Output = Result<Self, Self::Error>>`, returns in 0.5.0 in a new shape, beside `AsyncFallibleContainer`, mirroring the synchronous pair `Container` and `FallibleContainer`: `AsyncContainer::new()` resolves to `Self`, for an async container with no fallible singleton, and `AsyncFallibleContainer::try_new()` resolves to `Result<Self, BuildError>`, for one with a fallible singleton (§8, [#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)).
* **`introspection` module** (`GraphDescriptor`, `NodeDescriptor`, `EdgeDescriptor`): return with `introspection = true`.
* **`SnapfitError` and the `Error` alias** (`ResolutionFailed`, `MissingDependency`, `InitializationFailed`): nothing is to be restored, since `BuildError` (§5.D) names the container and the field that failed, sync or async ([#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)).
* **`ConstructionPlan::parallel_batches`** (groups of independent async singletons): the planner computed them but the generator never used them. Nothing is to be restored: a concurrent build (§8) starts each singleton as soon as the singletons it needs are built, instead of in rounds ([#38](https://github.com/marlon-sousa/snapfit-rs/issues/38)).
* **The `snapfit::container` module**, public in the alphas: it held only the `Container` trait, which the crate re-exports, so the trait is reached as `snapfit::Container` alone ([#88](https://github.com/marlon-sousa/snapfit-rs/issues/88)). Nothing is to be restored.

### Removed from the macros

* **`#[derive(Container)]`**: removed before 0.1.0 ([#32](https://github.com/marlon-sousa/snapfit-rs/issues/32)), so that a container has one way to be declared. A derive can only add code next to the struct, never rewrite it, so it could never take a transient or a parent, each of which leaves the struct changed; on the stable build it generated the same code as `#[container]`. `#[derive(Container)]` is now the compiler's own "cannot find derive macro" error. The `Container` trait stays. Adding a derive form back later would break no one, but it needs a reason `#[container]` cannot meet.

* **`constructor = <fn>`**, stable in 0.1.0-alpha.1: replaced by `build = constructor(<fn>)` (§5), so that every way of building a field is a value of one setting and two of them cannot be written on one field. `constructor` is now a setting `#[singleton]` does not know. Nothing is to be restored.
* **`builder = <fn>`**, which was unstable: replaced by factories ([#40](https://github.com/marlon-sousa/snapfit-rs/issues/40)), which build the same dependencies from inputs passed by name instead of by position, and which ship as stable. `builder` is now a setting `#[singleton]` does not know, and the `<ContainerName>Builders` companion trait once planned for it is dropped. Nothing is to be restored.
* **`#[container(mode = ...)]`**, which was unstable: removed in 0.5.0. A container is async when one of its singletons is (§8), as it is fallible when one of its singletons is, so it has nothing to declare. snapfit no longer knows the setting: `mode` is refused like any setting `#[container]` does not know, at the setting, with the settings it has (§2). Nothing is to be restored ([#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)).
* **A bare `async` on a field**, which was unstable: replaced in 0.5.0 by `async = true`, a boolean value as `fallible` takes. A bare `async` is refused at the field, asking for `async = true` (§8).
* **`#[container(leaf_build = ...)]`**, stable from 0.1.0 to 0.4.0: moved in 0.5.0 into `field_defaults`, as `#[container(field_defaults(leaf_build = ...))]`, beside the other defaults of the container's fields (§2). snapfit no longer knows it on `#[container]` itself: written there, it is refused like any setting `#[container]` does not know, at the setting, with the settings it has, `field_defaults` among them (§2). A `leaf_build` in braces syn cannot read, such as `leaf_build = constructor{start = open}`, is instead told in snapfit's words to write it inside `field_defaults` (see "Container shapes refused" below). This breaks code written for 0.4.0, which must move the setting into `field_defaults(...)`, and the changelog says so ([#225](https://github.com/marlon-sousa/snapfit-rs/issues/225)).

### Held back from The Snapfit Book

Each edition of the book, from `v0.1.0` on, teaches only the stable API of its release. Up to the 0.4.0 edition, its chapter on the unstable asynchronous containers was kept, with its example and expected output, in `book/unreleased/`. From the 0.5.0 edition nothing is held back: that draft is replaced by the chapters on asynchronous containers, concurrent builds and async transients, and `book/unreleased/` goes ([#229](https://github.com/marlon-sousa/snapfit-rs/issues/229)).

### Container shapes refused

These are compile errors that point at the offending field or container, instead of generating code that does not compile:

* **Generic containers** (`struct Repo<T>`): planned; the generated `impl` blocks and getters need a design for bounds first.
* **`#[cfg]` / `#[cfg_attr]` on a dependency field**: conditional dependencies would change the graph per build, so they are refused, also when written as raw identifiers, `#[r#cfg]` and `#[r#cfg_attr]`, which rustc reads the same way ([#258](https://github.com/marlon-sousa/snapfit-rs/issues/258)).
* **Trait-object fields without a way to build them**: a trait object has no constructor or builder to call. An `Arc<dyn PaymentGateway>` field that names no `implementation` (§5.E) and has no `build = factory` is refused, and the error offers both. Any other type whose value is a trait object, which is a type that has `dyn Trait` itself as a type argument once the field's own `Arc` is set aside, such as `Box<dyn PaymentGateway>`, `Arc<Box<dyn PaymentGateway>>` or `Arc<Archive<dyn Store>>`, needs `build = factory` (§5.B), and its error says so. Both errors are the same on both builds. A type that keeps a trait object only deeper in its type arguments, such as behind a pointer of its own in `Arc<Controller<Arc<dyn PaymentGateway>>>` or `Controller<Box<dyn PaymentGateway>>`, is not a trait object: it is built like any other field, by its `new`, its `build` or `leaf_build`, and the trait object is one of the values its constructor takes ([#136](https://github.com/marlon-sousa/snapfit-rs/issues/136)). Holding the concrete type (`Arc<StripeGateway>`) still works, and a constructor that takes `Arc<dyn PaymentGateway>` accepts that field, because Rust converts the `Arc` where the generated code passes it. Static dispatch (§7) is another way, for a closed list of implementations.
* **`#[dispatch(...)]` on a field**, the syntax planned for static dispatch before 0.3.0: refused at the field, naming its replacement, `static_dispatch_for` on the container (§7).
* **Static dispatch that cannot be followed** (§7): a trait holding what a `match` cannot forward, such as a method with no receiver, an associated const or a macro called among its items, refused at that item; an `unsafe trait`; `#[snapfit::static_dispatch]` on anything but a trait, more than once on one trait, or with any argument but `crate = <path>`; a `static_dispatch_for` or `extend_static_dispatch` that cannot be read, that names a type the container does not declare, or that leaves a dispatched type with no implementation; a field typed with a declared name that has neither `implementation` nor `build = factory`, or names it through a path; `implementations` on a field without `build = factory`, or `implementation` beside it; and, inside a function, an implementation written with `self::` in one place and without it in another that names two different types, refused at the second spelling.
* **`#[snapfit::static_dispatch(remote = <path>)]`**, static dispatch of a trait of another crate through a copy of it that snapfit would generate: planned, refused as not implemented yet ([#140](https://github.com/marlon-sousa/snapfit-rs/issues/140)).
* **An `implementation` that cannot be followed** (§5.E): a bare `implementation`, one in parentheses, a quoted one, one that is no type the container can build (`impl Reader`, `_`, `dyn Reader`, `3`), and a second one, are refused at the field. So are an `implementation` on a field whose type holds no trait object and is neither `Name` nor `Arc<Name>` for a name the container's `static_dispatch_for` declares (§7), on a trait object held in anything but an `Arc`, on a type that keeps its trait object deeper in its type arguments, and beside `build = factory`, where a dispatched field is asked for `implementations` instead. `implementations = [A, B]`, the variants a factory returns, is refused on every field but one of a dispatched type built by `build = factory` (§7), and so are an empty list, a value that is not a list, a list given to `implementation`, and both settings on one field. An entry of the list with nothing between two commas, such as `[Postgres,,]`, is told to remove the extra comma, while a quoted entry with no type in it, such as `""`, is told it holds no type and asked for each type unquoted ([#339](https://github.com/marlon-sousa/snapfit-rs/issues/339)).
* **`build` values that are not a way of building** (§5), and **`constructor(...)` values that are not a plain function name** (`"connect()"`, `Db::connect`).
* **`build = default` with `deps`**: `Default::default()` takes nothing, so the field's `deps` would never be passed.
* **`build = default` on an async field**: `Default::default()` cannot be awaited (§8). The error states the fact and names the ways out without asking for one, in the words of a field that cannot follow a default (§2), such as "field 'region' is async, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited" ([#225](https://github.com/marlon-sousa/snapfit-rs/issues/225)).
* **A dependency label without `build = builder`** (`deps = [disk = folder_files]` on a field built another way): only a builder has setters for a label to name.
* **A `deps` entry that is not another field's name**, a label written `setter = field` or `parent(<name>)`, such as `config + 1` or `a::b = config`, and a `deps` that is not a list in square brackets, such as `deps = config`, or that writes its list in parentheses, such as `deps(config)`, which is told to write the same entries in square brackets, `deps = [config]`, when each is an entry `deps` takes (the next entry says what the other forms are told) ([#69](https://github.com/marlon-sousa/snapfit-rs/issues/69)). Each bad entry is its own error at the field, and every one is reported in the same compile, beside any other problem of the same attribute ([#65](https://github.com/marlon-sousa/snapfit-rs/issues/65)).
* **A setting written in square brackets or braces where snapfit takes parentheses, or a value after `=`** ([#252](https://github.com/marlon-sousa/snapfit-rs/issues/252)): a field's attribute written `#[singleton[...]]` or `#[transient{...}]`; `static_dispatch_for[...]` or `extend_static_dispatch{...}`; `async`, `fallible` or `concurrent_build` with its value in brackets, such as `async[true]`, also inside `field_defaults(...)`; `deps[...]` or `deps{...}`; and `implementation`, `context` or `error` with its type in brackets, such as `implementation{Disk}`. So is `field_defaults[...]` or `field_defaults{...}` (§2). Each is refused beside every other problem, naming the brackets written, such as "'deps[config]' leaves out the equals sign before its square brackets; write deps = [config]" or "async takes its value after '=', not in braces; write async = true, or async = false", and never read as if written in parentheses, nor refused in words about parentheses the user did not write. A field's attribute and a dispatch attribute are told to write their own settings in parentheses, such as "write #[singleton(build = default)]" or "write it as static_dispatch_for(Database as Db)", or, with no settings, `#[singleton]` and the dispatch attribute's example. What they are told to write leaves out every empty entry, one with nothing before its comma, also inside parentheses and square brackets in a setting, so that `#[singleton[fallible = true,, deps = [config]]]` is told to write `#[singleton(fallible = true, deps = [config])]`; every comma is kept where it may be needed: in what braces hold, which is code; in the brackets right after a `!` or a `#`, such as `cache!(a,, b)`, since they may be a macro's own; and right after a `<`, as in `Foo<, u8>`, since the `<` may be a comparison. Each points where snapfit's other refusals of the same setting point (see the paragraph on repeated settings below): at the setting inside `#[container(...)]`; on a field, at the field's attribute, except that a `deps`, `fallible` or `async` written again, or written beside a setting that cannot be read, points at itself. `implementation`, `context` or `error` followed by empty brackets is refused as having no type; one whose brackets hold one type, also before a trailing comma, such as `context[&Config,]`, is told to write that type, `context = &Config`; one whose brackets make a type only in square brackets, such as `context[u8; 4]` or `context{u8; 4}`, is told to write that array, `context = [u8; 4]`, also when its brackets hold that array, such as `context([u8; 4])`, except for `error`, and for `implementation`, which builds no array and is asked for its type, such as implementation = StripeGateway; and a `context` whose brackets hold several types, such as `context{Config, Clock}` or `context(Config, Clock)`, is told to write their tuple, `context = (Config, Clock)`, while an `error` given several types or an array, such as `error[OpenFailed, Timeout]`, which takes one error type, is asked for one, such as error = OpenFailed, and an `implementation` given several types, such as `implementation{Disk, Memory}`, which takes one, is pointed to `implementations = [Disk, Memory]`. Brackets that hold no type the setting takes, such as `context[Config Clock]`, `error{OpenFailed,,}` or `implementation[dyn Reader]`, are refused with no type to copy, asking for one after an equals sign, such as "write its type after an equals sign, such as context = &ReportRequest". A `deps` or `implementations` whose brackets hold one list in square brackets, also before a trailing comma, such as `deps([config])` or `implementations{[Postgres],}`, is told to write that list, `deps = [config]`, never a list inside a list, and `implementations` so given an empty list is told it lists no type ([#309](https://github.com/marlon-sousa/snapfit-rs/issues/309)); brackets holding square brackets that make no such one list, such as `deps([config], [disk])`, `deps([config] + 1)` or `implementations([Postgres],,)`, and a list one of whose entries starts with another list, such as `deps([[config]])` or `implementations([[Postgres]])`, or, for `deps`, which lists only fields, with an array, such as `deps([[config; 4]])`, leave no one list to copy, and so do an array's contents, brackets holding a semicolon outside any inner brackets, such as `deps(config; 4)`, `implementations[u8; 4]` or `implementations{Postgres; Sqlite}`, whose words say they write an array; each is asked to write one list after an equals sign, such as deps = [config]. `implementation` given an array's contents, such as `implementation(u8; 4)`, is asked for its type, as for an array. Brackets whose entries, or whose one list's entries, are not all entries the setting takes, such as `deps(config + 1)`, `implementations{dyn Reader}` or `implementations([dyn Reader])`, have no list to copy either: they are told they hold an entry that is no field, or no type the container can build, and asked to write one list after an equals sign; `implementation([dyn Reader])` is asked for its one type. An array, such as `[u8; 4]`, is a type and no list. An `implementation` whose brackets hold one list, such as `implementation([Postgres])`, is pointed to `implementations = [Postgres]`, or, for an empty list, asked for its one type; one whose brackets hold other square brackets, such as `implementation([Postgres], [Sqlite])` or `implementation(Postgres, [Sqlite])`, is pointed to `implementations` with one list; and one whose brackets hold an array, such as `implementation([u8; 4])`, is asked for its type as for any array ([#316](https://github.com/marlon-sousa/snapfit-rs/issues/316)). `implementations[...]` and `implementations{...}` are refused as `deps` is, such as "'implementations[Postgres]' leaves out the equals sign before its square brackets; write implementations = [Postgres]", and `implementations[]` or `implementations{}`, which list no type, ask for the types, such as implementations = [Postgres, Sqlite], while `implementations(...)` holding neither a list in square brackets nor an array's contents keeps the refusal of a value that is not a list. What brackets right after a field setting's word hold is read as the setting reads its value after `=` ([#252](https://github.com/marlon-sousa/snapfit-rs/issues/252)): `deps` whose brackets hold entries between commas, or one list of them, has each read as an entry of `deps = [...]`; `implementations` whose square brackets or braces hold types between commas, or whose brackets hold one list of them, has each read as an entry of `implementations = [...]`; and `implementation`, `context` or `error` whose brackets hold one value, also before a trailing comma, has it read as its value after `=`, whether or not it is a type the setting takes. The refusal of the brackets then no longer stops the rest of the field. Each entry or type the setting refuses is refused right after the brackets, in the words it would get after `=`, such as "the deps entry 'config + 1' is not the name of a field" or "'dyn Reader' is not a type the container can build", and the brackets are then told they hold an entry the setting does not take, never to copy it. What is read is checked as any setting written after `=` is, so that `deps(cnfig)` is also told the container has no dependency 'cnfig', `deps[config, config]` that config is listed twice, `deps{a::b}` that 'a::b' is an unknown dependency, as `deps = [a::b]` is, `implementations{Postgres}` on a field of no dispatched type that only such a field takes `implementations`, `context(&Config)` on a singleton that a singleton takes no context, and `error(std::io::Error)` on a field that cannot fail that it names an error type but cannot fail. The refusal of the brackets is reported with the problems of the field's attribute, so the container's own problems with what was read may be reported before it. Brackets that hold several types for a setting that takes one, an array's contents, square brackets that make no one list, what reads as no list at all, such as `deps(config,,)` or `implementations{"Postgres" Sqlite}`, and an empty list, such as `implementations([])`, are only refused, as above, and so are `implementations(...)` holding no list in square brackets and `implementation` holding a list or an array, such as `implementation([Postgres])` or `implementation([u8; 4])`, which `implementation = [...]` reads as a list. The arguments of `#[snapfit::container]` and of `#[snapfit::static_dispatch]` are the exception: Rust hands an attribute macro only what its brackets hold, so `#[snapfit::container[...]]` and `#[snapfit::container{...}]` cannot be told from `#[snapfit::container(...)]` and are read as it.
* **A setting written in a shape it does not take, which syn or darling would refuse in their own words** ([#293](https://github.com/marlon-sousa/snapfit-rs/issues/293), [#294](https://github.com/marlon-sousa/snapfit-rs/issues/294)): `build`, `leaf_build` or `crate` with its value in brackets, such as `build(default)`, `field_defaults(leaf_build[default])` or `crate[di]`, is told to write it after an equals sign, "build on field 'config' takes its value after '=', not in parentheses; write build = default", offering the value its brackets hold when the setting takes it, and every way the setting takes when they hold none. `parent` in brackets, and `introspection` in brackets holding `true`, are refused as planned, as any `parent` or `introspection = true` is; `introspection` in brackets holding anything else is told "introspection takes its value after '=', not in square brackets; write introspection = false, or leave introspection out". A setting written with brackets and then an equals sign, such as `context[Config] = Config` or `deps[a] = [b]`, whatever its word, is told "'context[Config] = Config' writes its value both in square brackets and after an equals sign; write it once, after the equals sign", except that `field_defaults`, whose settings go in parentheses, is told to write its settings once, in parentheses, `field_defaults(...) =` with nothing after it being told "'field_defaults(fallible = true) =' writes field_defaults in parentheses and nothing after its equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)", and brackets followed by `=` and nothing, such as `fallible{true} =`, are told "'fallible{true} =' writes its value in braces and nothing after its equals sign; write the value after the equals sign". `builder` or `constructor` followed by braces, such as `build = builder{start = open}` or `leaf_build = constructor{open}`, is told "'build = builder{start = open}' writes what builder takes in braces; write it in parentheses: build = builder(start = open)" when the setting takes the build the parentheses make, and every way the setting takes otherwise; any other word followed by braces, such as `build = default{a = b}`, is told "'build = default{a = b}' is not a way of building; write build = default, build = factory, build = builder, or build = constructor(connect)". A build in braces syn cannot read, written where its setting is not taken, such as `build = builder{start = open}` inside `field_defaults(...)` or `leaf_build = constructor{start = open}` on a field, and `field_defaults(...) = x` anywhere but `#[container(...)]`, are told "field_defaults takes no setting build; leave it out", except that a `leaf_build` in braces syn cannot read written on `#[container(...)]` itself, such as `#[container(leaf_build = constructor{start = open})]`, is told "#[container(...)] takes leaf_build only inside field_defaults; write it there, such as field_defaults(leaf_build = constructor(open))"; a form syn reads, such as `leaf_build = constructor{open}` on a field, is refused as any setting the list does not have (§2), and a setting the list does not have written with brackets and then `=`, such as `deps[a] = [b]` inside `field_defaults(...)`, gets the words of its shape, then those of a setting the list does not have once written after `=`. A setting written again, where one of its copies is written in such a shape, is refused as written again as any setting written again is (§2), beside the refusal of the shape: at the later copy, except that on a field `implementation`, `implementations`, `context` and `error` keep their own words at the field's attribute, and a setting the list does not have is refused by name at each copy syn reads, never as written again. Each is refused beside every other problem of its attribute, and each setting around it that reads is checked too and points at itself, each copy of a setting written again included, except that on a field `implementation`, `implementations`, `context` and `error`, and one of those written again, point at the field's attribute; a setting in such a shape written again is refused at each copy for its shape. A setting syn cannot read in any other shape, such as `async = true false`, still refuses its attribute in syn's words. A value a `macro_rules!` passes as an expression, such as `$v` in `#[singleton(deps $v)]` called with `[config]`, is read as if written by hand, so that `deps $v`, `async $v` and every other setting followed by brackets get the words their brackets get when typed. A type or path written from the root is quoted as written, such as `'::std::vec::Vec<_>'` or `'&'b ::std::path::Path'` ([#303](https://github.com/marlon-sousa/snapfit-rs/issues/303)). So is a qualified path, with the space before its `<` where it starts a type, such as `'(u8, <Vec<u8> as IntoIterator>::Item, _)'`, a group, with the space before its `(` where it starts a type, such as `impl (Fn(u8))`, and a single colon, such as `Item: Clone` ([#308](https://github.com/marlon-sousa/snapfit-rs/issues/308)).
* **An `introspection` that is not `true` or `false`, and a `parent` that is not a path** (`introspection = maybe`, `parent = 3`): refused at the setting in snapfit's words, `introspection` asking for `introspection = false` or for leaving it out, and `parent` saying that it takes the path of the parent container and is planned ([#320](https://github.com/marlon-sousa/snapfit-rs/issues/320)).
* **A repeated `deps` entry**, the same field passed again to the same setter, such as `deps = [config, config]` or `deps = [disk = folder_files, disk = folder_files]`: it is refused at the field, once for each entry repeated ([#69](https://github.com/marlon-sousa/snapfit-rs/issues/69)). A builder may still pass one field to two setters, such as `deps = [reader = pool, writer = pool]`.
* **Two `deps` entries that pass different fields to the same builder setter**, and **`builder(...)` settings other than `start` and `finish` with a bare function name each.**
* **A bare `fallible`, and a `fallible` that is not `true` or `false`** (`fallible = "true"`, `fallible(true)`): refused at the field, asking for `fallible = true` (§5.D).
* **`build = default` with `fallible = true`**: `Default::default()` cannot fail. Its error reads as the async one above, "field 'region' is fallible, and build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result", which replaces, from 0.5.0, the words "field 'region' is built with build = default, which cannot fail; remove fallible = true, or build it another way" ([#225](https://github.com/marlon-sousa/snapfit-rs/issues/225)).
* **An async or fallible leaf that `leaf_build = default` would build**: `Default::default()` can neither be awaited nor fail, so a field with no `deps` and no `build` of its own, in a container whose `field_defaults` say `leaf_build = default`, is refused at the field when it is async or fallible. `leaf_build = constructor(<fn>)` builds such a leaf as `build = constructor(<fn>)` would, awaited or returning a `Result` (§5, [#225](https://github.com/marlon-sousa/snapfit-rs/issues/225)).
* **A bare `async`, and an `async` that is not `true` or `false`** (`async = "true"`, `async(true)`): refused at the field, asking for `async = true` (§8).
* **A `field_defaults` that cannot be followed** (§2): bare; empty, since it sets no default; not a list of settings in parentheses; written more than once; holding a setting other than `leaf_build`, `async` and `fallible`, or one of them more than once; or holding a value that setting refuses, such as a bare `async`, `fallible = "true"` or `leaf_build = factory`. Each problem is reported beside every other: at `field_defaults` when it is bare, empty, not a list or written more than once, and otherwise at the setting inside it that the problem is about.
* **A field that cannot follow a default of `field_defaults`**: a field that a default makes async or fallible, but whose way of being built can be neither awaited nor fail, such as `build = default`, is refused at the field. The error states the fact, and may say which ways out exist, without asking for one: whether the field says `async = false` or is built another way is the developer's choice (§2).
* **`concurrent_build = true` on a container with no async field**, singleton or transient: refused at the setting, since it has nothing to build concurrently; and a `concurrent_build` with no value, or that is not `true` or `false` (`concurrent_build = "true"`), refused at the setting (§8).
* **A field whose getter would be a provider's** (`cart_provider` beside a transient `cart`): refused at the field, naming both (§4.B).
* **A `context` that cannot be followed** (§4.C): on a singleton; bare, repeated, or not a type the container can name; a type macro anywhere in it; a `&mut` reference; a named lifetime other than `'static`, and any written `'_` or left-out `&` lifetime other than the outer reference's own, outside `fn`, `Fn`, `FnMut` and `FnOnce` types; `Self` anywhere in it; and on a factory transient that lists a dependency named `context`.
* **An `error` that cannot be followed** (§4.D): on a transient that is not fallible, by its own `fallible` setting or by `field_defaults` (§2), including one that says `fallible = false` under a default `fallible = true`; bare, repeated, or not a type the container can name, `Self` included; a fallible field of a typed chain whose name gives no variant name; and, planned and refused as not implemented yet, on a singleton.

---

## 1. Vision & Core Philosophy

Most dependency injection frameworks in Rust fall into two undesirable extremes:
1. **Invasive Java/C# ports** (`lockjaw`, `waiter`): Pollute business logic with intrusive macros (`#[inject]`, `#[component]`), require complex DSLs, and rely heavily on dynamic runtime downcasting (`dyn Any`).
2. **Dynamic Service Locators** (`axum::State`, `actix_web::web::Data`, `dptree`): Lack compile-time dependency graph verification, cannot detect cycles, and enforce `Arc<dyn Trait>` runtime indirection.

**`snapfit`** solves this by inverting the dependency declaration: **the container struct declares the wiring, leaving domain structs 100% pure Rust.**

### Key Design Pillars:
* **Zero Domain Pollution:** Your services, repositories, and controllers require **zero framework macros or traits**. They are standard Rust structs with plain `pub fn new(...)` constructors. The one exception is a trait dispatched statically, which carries `#[snapfit::static_dispatch]` where it is defined (§7).
* **Compile-Time Graph Verification:** The container macro builds the Directed Acyclic Graph (DAG) during `cargo build` and rejects dependency cycles with compile errors.
* **Zero-Cost Direct Getters:** Direct, compile-time checked getters (`get_<dep>()`) for fast production code — singletons are cloned on read, and transients are freshly constructed on every call with zero `dyn Any` overhead.
* **First-Class Static Polymorphism:** One generated type stands for a closed list of a trait's implementations, called through a `match` with no vtable, so backends swap and tests build a mock variant without `Arc<dyn Trait>` (§7).
* **Eager Async Boot with Synchronous Getters:** All async connections (databases, external APIs) are resolved while `AppContainer::new().await` builds the container, with no runtime assumed, while the getters of its singletons remain **100% synchronous, non-blocking, and instant** for web request handlers (§8).
* **Child Containers & Testing Overrides (planned, §9 and §10):** Fluent `.builder().with_*(mock)` overrides for testing, and macro-driven child containers that copy parent singletons for request-scoped workflows.

---

## 2. Declarative Container Syntax & Settings

A container in `snapfit` is declared using the `#[container]` procedural attribute macro.

```rust
use std::sync::Arc;
use snapfit::container;

#[container]
#[static_dispatch_for(OrderStore as ShopStore)]
pub struct AppContainer {
    // 1. Leaf Singleton: Instantiated via Config::new()
    #[singleton]
    config: Arc<Config>,

    // 2. Singleton with dependencies: calls Database::new(config)
    #[singleton(deps = [config])]
    db: Arc<Database>,

    // 3. Singleton with multiple dependencies of the same type:
    #[singleton(deps = [read_db, write_db])]
    repo: Arc<UserRepo>,

    // 4. Transient dependency: Stripped from struct memory; created on every get
    #[transient(deps = [db])]
    user_controller: UserController,

    // 5. Factory (built by a function the user writes, §5.B)
    #[singleton(deps = [config, db], build = factory)]
    auth: Arc<AuthService>,

    // 6. Static dispatch (§7): ShopStore is declared by #[static_dispatch_for(OrderStore as ShopStore)]
    // under #[container], and this field holds its PostgresStore variant
    #[singleton(implementation = PostgresStore)]
    orders_store: Arc<ShopStore>,
}
```

### Container Settings Reference (`#[container(...)]`):

| Setting | Options | Default | Description |
| :--- | :--- | :--- | :--- |
| **`parent`** | Type Identifier | None | (Planned) Marks this container as a Child Scope copying/inheriting singletons from a parent container. |
| **`field_defaults`** | `field_defaults(leaf_build = ..., async = ..., fallible = ...)`, each setting optional, at least one written (below) | None | How the container's fields are built when they do not say: `leaf_build` for every field with no `deps` and no `build` of its own (§5), `async` and `fallible` for every field, singleton or transient, that does not write its own (below). |
| **`concurrent_build`** | `true`, `false` | `false` | Whether the singletons of an async container, and the fresh values of an async transient, are built concurrently, each as soon as what it needs is built, or one after another (§8). |
| **`introspection`** | `true`, `false`, also in quotes (`"true"`), or the bare word for `true` | `false` | (Planned) When `true`, generates `.dependency_graph()` and runtime inspection methods for BDD testing or runtime visualization. |
| **`crate`** | A path, unquoted | `::snapfit` | The path the generated code reaches snapfit's runtime crate through, for a crate that depends on snapfit under another name, such as `di = { package = "snapfit", version = "0.5" }`, or reaches it through another crate that re-exports it: `#[container(crate = di)]` ([#162](https://github.com/marlon-sousa/snapfit-rs/issues/162)). |

`crate` takes a path written as Rust writes one, such as `di`, `::di` or `my_app::di`, and every path the generated code writes to snapfit, such as `::snapfit::Container`, then starts from it instead. A quoted value, such as `crate = "di"`, is refused, asking for it unquoted, and so is a value that is not a path, such as `crate = 3`. A crate that renames snapfit writes the macros through the name it gives, such as `#[di::container(crate = di)]`.

A setting of `#[container]`, or of a field's attribute, written more than once is refused in snapfit's words each time it is written again, such as "the setting 'crate' is written more than once; keep one", beside the attribute's other problems and every other problem of the container, such as an unknown dependency of another field, and the value of each copy is still checked ([#248](https://github.com/marlon-sousa/snapfit-rs/issues/248)): a repeat never stops snapfit's other checks; a setting the attribute does not have is refused by name each time it is written, never as written again, and a second `implementation` keeps its own words, "implementation is given more than once; give the field one type to build". A setting that takes a value but is written with none, `crate`, `concurrent_build` or `field_defaults` on the container, or `build` on a field, is refused saying so, such as "the setting 'crate' needs a value, such as crate = snapfit", and `parent` written with no value is refused as planned, like any `parent`. Each error about one setting of `#[container]` that reads points at that setting, as each refused argument of `#[snapfit::static_dispatch]` does (§7); a setting the attribute does not have points at itself too, on `#[container]`, inside `field_defaults` and on a field, and so does a value written with no setting's name, such as `"a"`, which is refused in darling's words. Each is an error of its own, reported beside the others, so that the same mistake written twice shows twice ([#288](https://github.com/marlon-sousa/snapfit-rs/issues/288)). A setting the attribute does not have is refused in snapfit's words, which offer the setting whose name is closest, when one is close enough, such as "#[singleton] has no setting 'bulid'; did you mean build?", and otherwise list every setting that works there, such as "the container has no setting 'mode'; its settings are crate, concurrent_build and field_defaults" or "field_defaults has no setting 'build'; its settings are leaf_build, async and fallible". They never offer a planned setting, such as `parent` or `introspection`, or one the attribute refuses: a `#[singleton]` is offered neither `context`, which only a transient has (§4.C), nor `error`, which is planned there (§4.D). On a field, each copy of `deps`, `build`, `fallible` or `async` written again points at that copy, with the problems of its value, so that the compiler shows every copy; when the field's attribute does not read, each problem of a setting that reads alone points at that setting too. A repeated `implementation`, `context` or `error`, and any other error about a field's settings not named here, points at the field's attribute ([#170](https://github.com/marlon-sousa/snapfit-rs/issues/170)). When a value's `<` and `>` can also be read as a type's generic arguments across a comma, such as `crate = a < b, concurrent_build = c > ::D`, the settings cannot be counted one way, so none of their errors points at a setting: they point at the container's name or at the field's attribute, where the compiler shows identical ones, such as the refusals of several copies of one setting, once.

### Field defaults (`field_defaults(...)`)

A container can say once how its fields are built when they do not say, so that a project whose fields are nearly all async, or nearly all fallible, does not repeat `async = true` or `fallible = true` on each of them ([#225](https://github.com/marlon-sousa/snapfit-rs/issues/225)):

```rust
#[container(field_defaults(leaf_build = default, async = true, fallible = true))]
pub struct App {
    // Sync and infallible: Default::default() can neither be awaited nor fail
    #[singleton(async = false, fallible = false)]
    config: Arc<Config>,

    // Async and fallible, from the defaults: Database::connect(config).await returns a Result
    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,
}
```

* **Spelled as a field spells it:** `async = true | false` and `fallible = true | false` are the defaults of the field settings of the same names (§8, §5.D); `leaf_build = default | constructor(<fn>)` is how a field with no `deps` and no `build` of its own is built (§5). Each is optional; left out, a field's `async` and `fallible` are `false`, and `leaf_build` is `constructor(new)`.
* **A field's own setting wins.** `#[singleton(async = false)]` is sync under `field_defaults(async = true)`, and a field's own `build` is never replaced by `leaf_build`.
* **Every field:** the defaults reach singletons and transients alike, and a `fallible = true` default makes a transient fallible for its `error` too (§4.D). Under `async = true`, every transient's getter is async, and a transient whose own build is not awaited says `async = false`; its getter is still async when a transient it receives as a fresh value is (§4.E).
* **A field that cannot follow a default is refused at the field**, never skipped silently: a field built by `build = default`, or by `leaf_build = default`, that a default makes async or fallible, since `Default::default()` can neither be awaited nor fail. The error states the fact, and may say which ways out exist without asking for one, since which fits is the developer's choice, such as "field 'region' is async, from the container's field_defaults, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited". A field that writes `async = true` or `fallible = true` itself beside `build = default` is refused in the same words, without "from the container's field_defaults" (§0).
* **At least one default:** an empty `field_defaults()` sets nothing and is refused at `field_defaults`, with words stating that it sets no default (§0).
* **Only in the group:** `leaf_build` is no longer a setting of `#[container]` itself, as it was until 0.4.0 (§0). `crate` and `concurrent_build` stay settings of `#[container]` itself, since they are not about how a field is built.

The settings are the arguments of the one `#[container(...)]` that declares the struct. A second `#[container]` on the same struct, in either order, is refused with `multiple #[container] attributes are not allowed`, pointing at the container's name, beside every problem of the macro's own arguments ([#248](https://github.com/marlon-sousa/snapfit-rs/issues/248)). It is reported once, however many there are, beside every problem found while reading the settings of each, and with no follow-on error about the struct's fields ([#363](https://github.com/marlon-sousa/snapfit-rs/issues/363)). What the settings ask for together, such as a planned setting or a `concurrent_build` with nothing to await, is checked once one `#[container]` is left. A second one is found when it is written `#[container]`, `#[snapfit::container]` or through the path that a readable `crate` of any of them gives, such as `#[di::container(crate = di)]`. An attribute of another library that is also named `container` and also takes such a `crate`, as in `#[other::container(crate = other)]`, cannot be told from it and is refused too. One written through any other path, such as `#[di::container]` where none gives a `crate` that can be read, or imported under another name, such as `use snapfit::container as wired;` then `#[wired]`, cannot be told from another crate's attribute: written after the first, it expands the struct again and reports that its fields have no snapfit attribute.

### Field-Level Attribute Vocabulary:

| Attribute | Role | Structural & Memory Impact |
| :--- | :--- | :--- |
| **`#[singleton]`** | **Singleton** | Stored in container struct. Initialized once at boot. Cloned on read. |
| **`#[singleton(deps = [a, b])]`** | **Singleton (With Dependencies)** | Stored in container struct. Created at boot passing dependencies in order. |
| **`#[transient]`** | **Transient** | **Stripped from struct memory storage.** Reconstructed on each `get_<name>()`. |
| **`#[transient(deps = [a])]`** | **Transient (With Dependencies)** | **Stripped from struct memory storage.** Reconstructed on each `get_<name>()` passing `a`. A singleton that lists it receives its provider (§4.A, §4.B). |
| **`#[transient(context = <Type>, ...)]`** | **Transient With a Context** | **Stripped from struct memory storage.** Its getter, `get_<name>(context)`, takes a value the caller knows, which its factory receives or which it passes on (§4.C). |
| **`#[transient(fallible = true, ...)]`** | **Fallible Transient** | **Stripped from struct memory storage.** Its getter is `try_get_<name>()`, which returns a `Result`, typed when every fallible field it builds names its `error` (§4.D). |
| **`#[singleton(deps = [...], build = ...)]`** | **Singleton (Built Another Way)** | Stored in container struct. Built once at boot by `Default::default()`, a named constructor, a factory, or a builder (§5). |
| **`#[singleton(deps = [...], build = factory)]`** | **Factory** | Stored in container struct. Built once at boot by the user's `build_<name>` method of the generated `<ContainerName>Factories` trait. |
| **`#[singleton(implementation = StripeGateway)]`** | **Singleton Typed as its Trait** | An `Arc<dyn Trait>` field, stored as declared. Built once at boot by the named type's `new`, `Default`, named constructor or builder, then wrapped in `Arc::new` (§5.E). |
| **`#[singleton(async = true, ...)]`** | **Async Singleton** | Stored in container struct. Built once by its `new`, its `build`, its `implementation` or the container's `leaf_build`, awaited; the container is then built by the async `new()` or `try_new()`, and its getter stays synchronous (§8). |
| **`#[transient(async = true, ...)]`** | **Async Transient** | **Stripped from struct memory storage.** Its getter, and its provider's `get`, are `async fn`, awaited on every call (§4.E). |
| **`#[singleton(fallible = true, ...)]`** | **Fallible Singleton** | Stored in container struct. Built once at boot by its `build`, or its type's `new`, which returns a `Result`; the container is then built by `try_new()` (§5.D). |
| **`#[singleton(implementation = MySql)] db: Arc<Db>`** | **Statically Dispatched Singleton** | A `Db` or `Arc<Db>` field, where `Db` is declared by the container's `static_dispatch_for`, stored as declared. Built once at boot like an `implementation` field, then wrapped in its variant, and in `Arc::new` when the field is an `Arc` (§7). |
| **`#[singleton(build = factory, implementations = [Postgres, Sqlite])] db: Arc<Db>`** | **Statically Dispatched Factory** | A `Db` or `Arc<Db>` field built by its factory, which returns one of the variants the list names; each joins the dispatched type's list (§7). |
| **`#[external]`** | **External Input (Planned)** | Passed as a parameter to `new(...)` or `try_new(...)`, sync or async, and exposed as a wireable leaf node in the DAG. |
| *(Unannotated field)* | **Pre-Init Computed (Planned)** | Populated via an optional `before_init` hook prior to DAG wiring and exposed as a wireable node in the DAG. |

A container written by a `macro_rules!` is read as if written by hand: a setting's value, a `deps` entry or any part of one that the macro passes as `$e:expr` means what the same words would mean typed into the attribute ([#64](https://github.com/marlon-sousa/snapfit-rs/issues/64)), and a field's type that the macro passes as `$t:ty`, such as `Arc<Mailer>` or `Arc<dyn Reader>`, is built as the same type typed into the struct ([#114](https://github.com/marlon-sousa/snapfit-rs/issues/114)).



---

## 3. Zero-Cost Direct Getters & Flexible Return Types

For each dependency field `foo: T`, the macro emits a strongly-typed, zero-cost getter returning `T`:

```rust
impl AppContainer {
    // 1. Singletons: Return the declared type directly via .clone()
    pub fn get_config(&self) -> Arc<Config> { self.config.clone() }
    pub fn get_db_pool(&self) -> sqlx::PgPool { self.db_pool.clone() } // Zero redundant Arc!

    // 2. Transient: Freshly evaluates constructor on every call; returns a new owned T
    pub fn get_user_controller(&self) -> UserController {
        let config = self.get_config();
        let db = self.get_db();
        UserController::new(config.clone(), db.clone())
    }
}
```

* **Zero `dyn Any` Indirection:** Resolution is 100% static and compile-time type-checked, with zero runtime downcasting or string lookup overhead.
* **No Forced `Arc<T>`:** Singletons require only `T: Clone`. If a type is already internally ref-counted (`sqlx::PgPool`, `reqwest::Client`) or a lightweight config struct, you declare it bare without a wasteful `Arc<Pool>` double indirection. A singleton whose type is not `Clone` is rustc's own error that the trait `Clone` is not implemented, at the type the field declares, not at `#[container]` ([#161](https://github.com/marlon-sousa/snapfit-rs/issues/161)), once, however many getters and providers clone it ([#291](https://github.com/marlon-sousa/snapfit-rs/issues/291)); a field typed as a dispatched type by value, such as `Db`, is reported there too when an implementation on its list is not `Clone`. Likewise, a field built by its type's `new`, or by the function `leaf_build = constructor(<fn>)` names, whose type, or the type its `implementation` names, has no such function, or one that takes another number of arguments than the field's `deps`, is rustc's own error at that type, not at `#[container]` or at `leaf_build`, so that each such field is reported in the same compile, two fields of one type included; and a dependency of another type than the function takes is rustc's own error at the dependency's type ([#171](https://github.com/marlon-sousa/snapfit-rs/issues/171)). A field built by a call that returns another type than the one it builds, such as a `Result` or an `Option` the field does not take, whether by its type's `new`, a constructor, its `leaf_build` or a builder, sync or async, fallible or not, is rustc's "mismatched types" at the field's type, or at the `finish` value for a builder, or at the `builder` word when `finish` is left out, once however many getters, providers or concurrent builds use the field, a type or an `implementation` that is a type macro too ([#301](https://github.com/marlon-sousa/snapfit-rs/issues/301)), with no edit suggested after `#[container]` or inside the user's type, such as an `.expect("REASON")` or a `?` ([#311](https://github.com/marlon-sousa/snapfit-rs/issues/311)); a field that names its `implementation` is reported at that value (§5.E).
* **Types in parentheses:** a type written in parentheses is read as the type inside them, and so is a trait object's bound, `dyn (PaymentGateway)`, as Rust reads them, wherever snapfit reads one, such as a field's type, `(Arc<dyn PaymentGateway>)`, or the type of an `implementation`, a `context` or an `error` after its equals sign, `context = (&ReportRequest)`; an error quotes it as written, and rustc's own warning about unnecessary parentheses is given at most once for each pair, where it is written: an entry of `implementations` or `extend_static_dispatch` spelt as the implementation its dispatched type already holds, but for its parentheses, gets none ([#361](https://github.com/marlon-sousa/snapfit-rs/issues/361)).
* **Fresh Transient Instantiation:** Calling `get_<transient>()` resolves its prerequisites and invokes the transient's constructor to return a brand-new instance on every call. A transient with a context takes it as the getter's one argument, one that can fail has `try_get_<transient>()` instead, which returns a `Result`, and an async one's getter is an `async fn`, awaited (§4).
* **Documented:** every getter, `try_get_<field>()` and `get_<field>_provider()` included, and the container's `new()` or `try_new()`, sync or async, carries a one-line doc comment, such as "Returns a clone of `config`, built once with the container.", so that a crate that warns on or denies `missing_docs` accepts what snapfit writes; the factories trait, its inputs structs and each of their fields, a dispatched type's alias, and each provider with its `get` and each error enum with its variants (§4) carry theirs too (§5.B, §7) ([#156](https://github.com/marlon-sousa/snapfit-rs/issues/156)).
* **Lints the user forbids:** what snapfit writes allows no lint that a container whose own names pass the lint would otherwise trip, so that a crate that forbids `dead_code`, `non_snake_case`, `non_camel_case_types` or `deprecated` accepts it ([#292](https://github.com/marlon-sousa/snapfit-rs/issues/292)). The names snapfit makes from a field's or the container's name, such as `get__cache_provider` for `_cache` or `Till_CartProvider` for `Till_`, carry the macro's own span, where rustc's naming lints do not look; the container reads each singleton it stores, and names each transient's getter and each provider's getter, through `snapfit::__private::Stored`, so that a singleton whose getter nobody calls is not reported as never read, nor a provider nobody asks for as never constructed, and names its `new` or `try_new`, so that a container nobody uses reports nothing ([#306](https://github.com/marlon-sousa/snapfit-rs/issues/306)). Three kinds of allow the user did not write stay, each on the item that needs it. `private_interfaces` stays on the items §4.D and §7 name. `deprecated` stays on what snapfit writes from a container or a field the user deprecated, as the next point says, and on forwarding items, as below. The impls of a dispatched trait and its supertrait checks keep the lint levels of the trait, the impls those of each associated type too, and each forwarding method or associated type those of the item it comes from: each `allow`, each `expect` as an `allow`, and `deprecated` as `allow(deprecated)`, under the condition of any `cfg_attr` that writes them (§7), so that what the user's trait quiets stays quiet and forwarding a deprecated item reports nothing. A crate that forbids `private_interfaces` and has an error enum or a dispatched type, or that forbids `deprecated` and dispatches a trait with a deprecated item, or deprecates a container or a field, is refused by rustc where snapfit writes that allow; for `deprecated`, rustc points at the `deprecated` it comes from, saying "allow(deprecated) incompatible with previous forbid".
* **Allows on a container or a field:** each `allow`, and each `expect` as an `allow`, that the user writes on the container or on a field holds in what snapfit writes from it too, so that `#[allow(deprecated)]` on a field whose type is deprecated, or on its container, quiets every place snapfit names that type ([#358](https://github.com/marlon-sousa/snapfit-rs/issues/358)). The container's allows go on every item snapfit writes for it, under the condition of any `cfg_attr` that writes them. A field's go on what names the types the field writes, its own, its `implementation` or `implementations`, its `context` and its `error`, and on the calls that build it: its getter, its provider's `get`, its factory's method, its field of each inputs struct and each provider, its variant of each error enum, the check of each implementation it names, and, in the code of `new()`, `try_new()` or another field, the statement or the argument that holds its value. So an allow on one field quiets no other field, which still warns once, at the type it names. A dispatched type's alias, one item that names the types of several fields, keeps the allows of them all, and the check of each type warns where a field, or a list of the container, that allows nothing names it; that check warns of a type named again in the same words at its first naming, and at a later one only when the first allows something, while a field whose value is built from the type it names, as with `build = default`, warns there whatever the others allow. An `allow` also quiets a deprecated function the field names in a setting, such as `build = constructor(read)`. A `warn`, a `deny` or a `forbid` stays where the user wrote it, on the struct: it holds for a singleton's own type, and not in what snapfit writes, so a container's allow quiets a transient whatever level the transient writes. An `expect` on the container or a singleton stays on the struct as written, and is fulfilled only by what the struct holds, the types of its singletons, so one that only a transient, an `implementation` or a function named in a setting would fulfil is reported by rustc as unfulfilled: write `allow` there. One on a transient, which the struct drops, is an `allow` alone, and rustc never reports it as unfulfilled. A refused container's aliases of its dispatched types keep the allows too. A container and fields that write no allow get none, and a crate that forbids a lint is refused by rustc at each allow of it on a transient, as it is at one on a singleton; an `expect` there is reported as the `allow` snapfit writes from it, and, on a singleton or the container, as the `expect` too.
* **A type rustc cannot find** is rustc's own error, once, at the word it does not know, wherever the type is written, such as the `Confg` of `Arc<Confg>`, an implementation of a dispatched type (§7), or a type in a trait marked `#[snapfit::static_dispatch]` or in its supertraits, and however its field is built. For a container snapfit accepts, rustc suggests no type parameter for the container, which takes none (§0), nor inside `static_dispatch_for` ([#360](https://github.com/marlon-sousa/snapfit-rs/issues/360)). For a dispatched trait snapfit accepts, which can take type parameters, rustc does not suggest one either, since with the suggestion the mistake would be reported two or three times ([#364](https://github.com/marlon-sousa/snapfit-rs/issues/364)); for a trait or a container snapfit refuses, it still can. Two forms of a trait with parameters keep the suggestion, on one of the errors: a type that a type macro in the trait names in its own definition, and one that a macro writing the trait is given apart from the trait's parameter, such as `store!(Store, Item, Arc<Ordr>)`, unless it stands between the trait's name and its closing brace. For a trait with no parameters, rustc does not suggest declaring a missing lifetime on the trait either, only nearer to it, such as on the method. A type that a type macro writes in its own definition is the exception: rustc prints it once and counts it once for each place that writes it, as for a transient (§4.A), and prints it a second time, with the suggestion, for a dispatched trait with parameters.
* **Deprecated containers and fields:** a container or a field marked `#[deprecated]` warns where the user's own code uses it, such as `Shop::new()`, a call of a getter of the field, a read of a singleton's field itself, or the user's `impl` of the container's factories trait, and nowhere in what snapfit writes ([#307](https://github.com/marlon-sousa/snapfit-rs/issues/307)). The items snapfit writes name a deprecated container through an alias, `__Snapfit<Container>`, hidden, private to the container's module and not part of the API, which allows `deprecated`: its `Stored` impl and the `const` naming its constructor, the impls of its `new()` or `try_new()` and of the traits they implement, its getters, the functions and impls that convert a named error, each call of a factory, and, for each `Self` a field's type or implementation writes, a provider's struct, `Clone` and `get`, the factories trait's methods and each inputs struct, and each dispatched type's alias and its checks (§4.B). The alias of a dispatched type that a refused container still writes, so that its struct still names it, has no hidden alias to name, so it allows `deprecated` itself, under the condition of the container's own `deprecated`. A field of a deprecated container is deprecated with it, so each singleton of a deprecated container, and each deprecated singleton, is written into the container, and read from it, in a statement of its own that allows `deprecated`. Nothing else allows it, unless the user does, so a deprecated function the user names in a setting, such as `build = constructor(read)`, still warns, whatever is deprecated. A container deprecated under a `cfg_attr`, such as `#[cfg_attr(feature = "legacy", deprecated)]`, gets the alias's allow and each statement's under the same condition. A container that is not deprecated, and has no deprecated field, gets no alias and no allow of `deprecated` but the user's own, so a crate that forbids `deprecated` accepts it; a container deprecated under a `cfg_attr` whose condition does not hold gets the alias, but its allow and each statement's sit under that condition, so none applies, and such a crate accepts it too. A type of the user's named like the alias, such as `__SnapfitShop` beside a deprecated `Shop`, in the same module, is rustc's own error about a name defined twice, at whichever of the two comes later, naming the other, followed by rustc's errors that the type has no such field, at each singleton. A container or a field marked `deprecated` twice is rustc's own error, reported once, "multiple `deprecated` attributes", and snapfit reports nothing of its own. Each getter of a deprecated field carries the field's `#[deprecated]` as written, with its note: a singleton's `get_<field>()`, and a transient's `get_<field>()` or `try_get_<field>()` and its `get_<field>_provider()`. So a user who calls one is warned with that note, such as "use of deprecated method `Store::get_config`: use the cart". The container's `Stored` impl names the getters of a deprecated transient, each in a statement of its own that allows `deprecated`. The container's own `#[deprecated]` is not passed on to its getters: only those of a field marked itself carry one, since a user who names the container is warned already. A `#[deprecated]` rustc cannot read, such as `#[deprecated = 5]`, on either kind of field is rustc's own error, once, at the attribute. Nothing else snapfit writes for the field is deprecated, neither a transient's provider nor its `get`, which are reached through a getter that warns, nor a factory's method and inputs struct, nor an error enum; and a field that depends on a deprecated one is not deprecated with it, so its getters do not warn.

---

## 4. Dependency Lifecycles & Struct Storage Rewriting

The `#[container]` attribute macro actively shapes the memory layout of the generated container struct:

| Lifecycle | Declaration | Storage in Container Struct | Resolution Behavior |
| :--- | :--- | :--- | :--- |
| **Singleton** | `#[singleton]` or `#[singleton(deps = [...])]` | **Stored in struct.** | Constructed once during `new()` or `try_new()`, awaited when the container is async (§8). Returned by `.clone()`. |
| **Transient** | `#[transient]` or `#[transient(deps = [...])]` | **Stripped from struct memory.** | **Zero struct bytes allocated.** Reconstructed on every `get_<name>()` call, or by its provider (§4.A to §4.E). |
| **Static Dispatch** | `#[static_dispatch_for(Trait as Name)]` on the container, fields typed `Name` or `Arc<Name>` | **Stored in struct as declared.** | Calls go through a `match` over the implementations, with no vtable (§7). |
| **Scoped (planned, §10)** | `#[container(parent = ...)]` | Inherited / Scope-local. | Clones/borrows parent singletons and instantiates request-local instances. |

### A. Transients (`#[transient]`)

A value with state of its own for one use, such as a cart with its own id or a request handler, must not be shared by every caller the way a singleton is. A `#[transient]` field is built afresh for every reader and never stored ([#39](https://github.com/marlon-sousa/snapfit-rs/issues/39)):

```rust
#[container]
pub struct Shop {
    #[singleton]
    config: Arc<ShopConfig>,

    // Calls Cart::new(config.clone()) on every get_cart()
    #[transient(deps = [config])]
    cart: Cart,
}
```

* **Left out of the struct:** the field is removed from the container's struct, so it costs the container no memory, and its type needs no `Clone`.
* **The getter builds it:** `get_<field>(&self) -> T` builds a new value on every call, from clones of the singletons it needs, and returns it.
* **Built every way a singleton is:** by its type's `new`, `build = default`, `build = constructor(<fn>)`, `build = builder`, `build = factory`, `leaf_build`, `implementation` and static dispatch (§5, §7), each called again for every value.
* **A mistake in what builds it is one error:** a transient is built afresh in its getter, in its provider's `get` and in every transient that lists it in `deps`, and each binds the value to the field's type as written, unless a factory builds it, whose `build_<field>` already gives its type, or the type holds a type macro or an `impl Trait`, which no binding may name; each dependency it receives as a value is that dependency's field type too, such as `Arc<dyn Trait>` for a field that names an `implementation` (§5.E). A mistake in what builds it, such as a `new` that returns another type than the field's, is then the same error at every place, which rustc shows once, however many transients list it, where the call is written, at the field's type, at its `implementation` value or at its `builder` word, a fallible or `async = true` transient's too, as a singleton's (§5.D) ([#287](https://github.com/marlon-sousa/snapfit-rs/issues/287), [#311](https://github.com/marlon-sousa/snapfit-rs/issues/311)); with incremental compilation, the default of a debug build, cargo still prints it once, though rustc counts it once for each place in the number of errors it reports. What an `async = true` transient awaits and is no future is one error too, at its `async` word ([#295](https://github.com/marlon-sousa/snapfit-rs/issues/295)). So is a mistake in a transient whose type, or whose `implementation`, holds a type macro, such as `session_type!()`, `Wrapper<session_type!()>` or `implementation = remote!()`, which every place would expand again in an expansion of its own: the container has a hidden associated function for each transient whose call builds a type holding a type macro, the type its `implementation` names or else its own, `__snapfit_type_<field>`, whose signature writes the type the call builds once, and every place checks the value against that function's type, at the field's type or at its `implementation` value ([#301](https://github.com/marlon-sousa/snapfit-rs/issues/301)). The function is not part of the API: user code never calls it, and its name and shape may change. A type macro may write lifetimes, such as `Pair<'_, '_>`, and `Self` passed to it in the field's tokens, such as `tag_type!(Self)`, names the container. A type macro that writes `Self` in its own definition, such as `macro_rules! tag_type { () => { Tag<Self> } }`, names the provider inside the provider's `get`, which snapfit cannot see, so the value its provider builds is not the type its getter returns. Such a transient built by its `new`, a `constructor` or a `builder` is refused, as rustc's "mismatched types", such as "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`", once for each provider that builds it, its own and those of the transients that list it. When the macro writes the field's type, that error is at the field, or at a builder's `finish` value, or its `builder` word when it writes no `finish`, and one more is at `#[container]`; when the macro writes the `implementation`, every error is at the `implementation` value. One built by a `factory` is refused in rustc's words, "the size for values of type `Self` cannot be known" where the factories trait writes the type, and "mismatched types" at the field, and an `error` the macro writes is refused as rustc's "mismatched types" wherever the error enum is written, with "`Shop` doesn't implement `Debug`" for a container that does not. One built by `default`, or one that names an `implementation` written out, such as `implementation = Plain` on an `Arc<dyn Named<tag_type!()>>`, whose field's type no check names, is not checked: it still builds, its provider's `get` returning the type named after the provider, when that type has what the build needs, such as a `Default` or an implementation of the trait for every type argument, and is refused in rustc's words otherwise, such as "the trait bound `Tag<ShopTagProvider>: Default` is not satisfied", or as "mismatched types" at the field for each transient that receives it as the container's type. A type macro that projects through `Self`, such as `<Self as HasTag>::Tag`, is refused in rustc's words, "the trait bound `ShopTagProvider: HasTag` is not satisfied", at the macro and, as rustc decides, once more where the type or the call is written, such as "named `new` found for type `_`" at the field, rustc 1.85, the minimum version, reporting the bound once more at `#[container]`, in place of the one at the field's type when the macro sits in a trait object's type argument; these errors are rustc's, as for a type macro rustc cannot expand. A type macro that writes an `impl Trait`, such as `impl Display`, is refused in rustc's words, "`impl Trait` is not allowed in paths", once for each place that calls the field's function through the type it writes. A type macro rustc cannot expand, such as a misspelt one or one that writes nothing, is refused in rustc's words at the field, and, since rustc writes `()` in its place, as an error that the unit type `()` has no `new` there too, and once more as "mismatched types" for each transient that receives it; a type the macro names that does not exist is refused as "cannot find type", which rustc prints once and counts once for each place that writes the type.
* **What a dependent receives** depends on how often the dependent itself is built:
  * a **transient** receives a fresh value of each transient it lists in `deps`, built for it alone, unless it cannot supply that transient's context, when it receives the provider (§4.C);
  * a **singleton** receives a **provider** of each transient it lists (§4.B), and calls it whenever it wants a new value. A singleton never keeps one transient value built at boot, which would make that transient a hidden singleton. A singleton's factory receives providers in its inputs the same way. A dependent that receives a provider, a singleton or a transient that cannot supply the context (§4.C), whose function, constructor or builder setter takes the transient's own type, or any type other than the provider, is rustc's own error that the types do not match, or that the provider lacks a trait the function asks for, at the type the transient declares, as a dependency of another type is (§5), not at `#[container]`; when several of its arguments do not match, rustc reports one error at the dependent and labels each transient's type ([#313](https://github.com/marlon-sousa/snapfit-rs/issues/313)).
* **Sync or async:** a transient whose constructor, factory or builder is awaited says `async = true`, and its getter is then an `async fn` (§4.E). Any transient may depend on the async singletons of an async container (§8), which exist once the container does.

### B. Providers (`<ContainerName><Field>Provider`)

A provider makes the values of one transient, on demand, wherever the container itself is not at hand: in a singleton built once that makes short-lived values, such as a connection service that opens a session for whichever server a user picks, in a factory, or in a task on another thread ([#177](https://github.com/marlon-sousa/snapfit-rs/issues/177)).

```rust
#[container]
pub struct Shop {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config])]
    cart: Cart,

    // Calls Checkout::new with the provider of cart, once, at boot
    #[singleton(deps = [cart])]
    checkout: Arc<Checkout>,
}

impl Checkout {
    pub fn new(carts: ShopCartProvider) -> Self { Self { carts } }
    pub fn start(&self) -> Cart { self.carts.get() }
}
```

* **The type:** each transient has a generated struct `<ContainerName><Field>Provider`, the field's name in PascalCase as for an inputs struct (§5.B), with the container's visibility and a one-line doc comment. It implements `Clone` by cloning each singleton it holds, so that a singleton that is not `Clone` is one error, at its type, however many providers hold it ([#291](https://github.com/marlon-sousa/snapfit-rs/issues/291)), and implements `Debug` by its name alone, such as `ShopCartProvider { .. }`, so that a service holding one can derive `Debug`. Its fields are private.
* **It owns what it needs:** a provider holds clones of the singletons the transient's chain needs, directly or through the transients it builds and the providers it hands on, never a borrow of the container. So it is `'static`, `Send` and `Sync` exactly when those singletons are, it can be cloned into another thread, and a singleton can take one while the container is being built.
* **`get`:** `get(&self) -> T` builds a new value, exactly as the transient's getter does; with a context, `get(&self, context: X)` (§4.C); for a transient that can fail, it returns what its getter returns (§4.D); for a transient whose getter is async, it is an `async fn` too (§4.E).
* **`Self` names the container:** a field's type that writes `Self`, such as `tag: Tag<Self>`, means the container in the provider as in the getter: snapfit writes the container's name for each `Self` the user wrote in the types and the code of the provider, its `get` included, so that `get_tag_provider().get()` returns `Tag<Shop>` and every transient that receives the field through its provider builds ([#296](https://github.com/marlon-sousa/snapfit-rs/issues/296)). The factories trait and the inputs structs (§5.B) and a dispatched type (§5.E) read `Self` the same way. A `Self` inside an item nested in the type, such as an `impl` written in a const block, names that item, as Rust reads it. A context is still refused when it names `Self` (§4.C). Only the `Self` the user wrote is renamed: a type macro that writes `Self` in its own definition, rather than in the tokens the field passes it, names the item it is expanded in, which snapfit cannot see: for a transient it is refused as §4.A says, and for a singleton a transient receives it is refused as "mismatched types" at the field once for each such transient.
* **From the container:** every transient has `get_<field>_provider(&self) -> <ContainerName><Field>Provider`, so that code outside the container depends only on the provider it uses.
* **Order and cycles:** a singleton that takes a provider is built after every singleton the provider holds. A singleton whose provider leads back to itself, directly or through other fields, is a cycle, refused as §6 says.
* **One name each:** a field whose own getter would be another transient's `get_<field>_provider`, such as a field `cart_provider` beside a transient `cart`, is refused at that field, naming both. A transient `cart_provider` whose getter can fail, and so is `try_get_cart_provider` (§4.D), clashes with nothing and is accepted; a fallible singleton `cart_provider` keeps `get_cart_provider` (§5.D) and is refused. Two transients whose names give the same PascalCase generate the same provider name, which rustc reports as defined twice, as for inputs structs.

### C. Contexts (`context = <Type>`)

Some values can only be built with something the caller knows at the moment it asks, such as the request being served. A transient declares the type of that context, and its getter takes it ([#177](https://github.com/marlon-sousa/snapfit-rs/issues/177)):

```rust
#[container]
pub struct Shop {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(context = &FilterParams, build = factory)]
    filter: Filter,

    #[transient(deps = [config, filter], context = &ReportRequest, build = factory)]
    report: Report,
}

let report = shop.get_report(&request);
```

* **One type:** `context = <Type>`, a type written in full, as `implementation` takes one (§5.E). The caller passes one value, usually a struct literal, so that two values of the same type cannot be swapped, and adding a field to the context changes the user's struct, not the getter.
* **Owned or borrowed, as the type says:** `context = ReportRequest` is consumed by the getter. `context = &ReportRequest` is borrowed and read only: the caller keeps it and may pass the same reference to several getters. The reference's lifetime is left out, or written `'_`, which means the same; `&'static ReportRequest` asks for a reference that lives as long as the program. A `&mut` reference is refused at the field, because it can be neither shared among dependencies nor cloned for them.
* **No other lifetime:** a named lifetime other than `'static`, such as `&'a ReportRequest`, and any written `'_` or left-out `&` lifetime other than the outer reference's own, such as `Request<'_>`, `&&ReportRequest` or `(&A, &B)`, is refused at the field. snapfit then gives every borrowed context whose outer lifetime is left out or written `'_` one lifetime, which is all an inputs struct has to declare, and a `&'static` context none; more lifetimes may come later, without breaking anyone. Lifetimes inside `fn(...)` types and the `Fn(...)`, `FnMut(...)` and `FnOnce(...)` forms, such as `Box<dyn Fn(&str) -> String>`, belong to those types, and are accepted. A lifetime a type's path leaves out, as in `&Request` for a `struct Request<'a>`, cannot be seen by snapfit: it is accepted where the context is only passed, and is rustc's own error about a missing lifetime where an inputs struct holds it.
* **No `Self`:** `Self` anywhere in a context is refused at the field, since it would mean the container in the getter but another type in the provider and the inputs struct.
* **The value does not keep a borrow:** the transient's own type cannot hold the context's lifetime. A type naming a lifetime, such as `Report<'a>`, is rustc's own error about an undeclared lifetime, at the getter that returns it, since the field is removed from the struct. In `Report<'_>`, the getter's `'_` is the borrow of the container or the provider, not of the context, so a value that borrows the context is rustc's own error that the lifetime may not live long enough. With a factory and a context borrowed for a left-out or `'_` lifetime, whose method's `'_` binds to its inputs struct and so to the context, `Report<'_>` is always that error; with a factory and an owned context, a `&'static` one or none, the inputs struct has no lifetime, and `Report<'_>` is rustc's own error about a missing lifetime. `Report<'static>` is a type like any other. An `impl Trait` is the exception, below.
* **An `impl Trait` a factory returns may keep the borrow:** `greeting: impl Display`, built by a factory with a context borrowed for a left-out or `'_` lifetime, may hold that context, since the `impl Trait` of the factory's method captures the lifetime of its inputs struct. In the getter and in the provider's `get`, each `impl Trait` of the field's type, also inside another type such as `Option<impl Display>`, then captures every lifetime, as edition 2024 has it, whatever the edition of the user's crate, also when the factory returns a named type in its place ([#359](https://github.com/marlon-sousa/snapfit-rs/issues/359)). So the value borrows the context, and the container or the provider it was got from, for as long as it lives, and one used after any of them is gone is rustc's own error in the caller's code. rustc may suggest `use<>` there, which it then refuses at the field, since the factory's method is a trait's; a value that keeps none of them says so as `impl Display + 'static`, and outlives them all. In `impl Display + '_`, the getter's `'_` is the container's or the provider's borrow, as in `Report<'_>`, and `&'static impl Display` asks for a value that lives as long as the program, so rustc refuses either for a value that may borrow the context: the first at the field, or at `#[container]` when the transient is async or can fail, and the second at the field, or at `#[container]` too, or only there, when the transient is async; `&'static (impl Display + 'static)` is accepted. An `impl Trait` from a factory with an owned context, a `&'static` one or none keeps the capture rules of the crate's edition, and so does one a type macro writes, such as `shown!()`, whose tokens snapfit cannot see: before edition 2024, one with a borrowed context whose factory returns an `impl Trait` is rustc's own error at the field, or at `#[container]` when the transient is async or can fail, once for the getter and once for the provider, even when it writes `'static`.
* **The getter:** `get_<field>(&self, context: X) -> T`, and `get(&self, context: X)` on its provider.
* **A factory receives it:** a transient built by `build = factory` gets one more field in its inputs struct, `context`, beside its `deps`. With a context borrowed for a left-out or `'_` lifetime, the inputs struct has a lifetime, such as `ShopReportInputs<'a> { config: Arc<ShopConfig>, filter: ShopFilterProvider, context: &'a ReportRequest }`, and the method takes `ShopReportInputs<'_>`; that lifetime is `'a`, or another name when the context already writes `'a`, such as in a `for<'a> fn(&'a str)` it holds. A `&'static` context gives it none. A factory transient with a context that also lists a dependency named `context`, written `r#context` or not, is refused at the field, since the inputs struct would hold two fields of that name.
* **An auto transient passes it on:** a transient built any other way may declare a context too. Its own constructor, `Default`, builder or `implementation` does not receive it. Its getter passes it to every transient in its `deps` whose context is the same type, and builds that dependency as a fresh value with it. Two contexts are the same type when they are written the same way once a written `'_` is read as left out, a type passed by a `macro_rules!` as `$t:ty` is read as if typed by hand, and a raw identifier is read as the plain one, so that `r#ReportRequest` and `ReportRequest` are one type ([#272](https://github.com/marlon-sousa/snapfit-rs/issues/272)). A type in parentheses is read as the type inside them, so that `&(ReportRequest)` and `&ReportRequest` are one type too ([#361](https://github.com/marlon-sousa/snapfit-rs/issues/361)). Other spellings of one type, such as `self::ReportRequest` beside `ReportRequest`, count as different, and the dependent receives the provider:
  * a borrowed context is the same reference for each of them;
  * an owned context is cloned for each of them but the last, in the order `deps` lists them, and moved into the last; an owned context passed on more than once is rustc's own error where it is not `Clone`.

  An auto transient with a context that none of its dependencies takes, such as a leaf built by `leaf_build`, which receives no context, still has a getter that takes it, and drops it once the value is built.
* **A dependent that cannot supply the context receives the provider:** a singleton; a transient with no context or with a context of another type; and every transient built by a factory, which then passes any context it chooses:

  ```rust
  fn build_report(inputs: ShopReportInputs<'_>) -> Report {
      let filter = inputs.filter.get(&inputs.context.filter_params);
      Report::new(inputs.config, filter)
  }
  ```

* **Only on a transient:** `context` on a singleton is refused at the field, since a singleton is built once, with no caller. A bare `context`, one that is not a type the container can name (`impl Trait` or `_` anywhere in it), and a second `context`, are refused at the field. So is a type macro anywhere in a context, such as `context = request_type!()` or `&Vec<request_type!()>`, since snapfit cannot see the references, lifetimes or `Self` it writes; a type a `macro_rules!` passes in, such as a `$t:ty`, is read as the type it holds.

### D. Transients that can fail (`try_get_<field>()`)

A transient whose constructor, builder or factory returns a `Result` says so with `fallible = true`, as a singleton does (§5.D), and its getter returns the failure instead of a value ([#179](https://github.com/marlon-sousa/snapfit-rs/issues/179)):

```rust
#[transient(deps = [vault], context = &ServerChoice, fallible = true, build = factory)]
session: Session,
```

The caller handles the failure:

```rust
match shop.try_get_session(&choice) {
    Ok(session) => session.run(),
    Err(error) => eprintln!("{error}"),
}
```

* **The getter is `try_get_<field>()`**, returning `Result<T, snapfit::BuildError>`, and the transient has no `get_<field>()`. Its provider's `get` returns the same `Result`. The `BuildError` names the container and the field whose own build failed, and keeps that field's error as its `source()`, as §5.D says.
* **Failure follows the value chain:** a transient's getter can fail when the transient itself is fallible, or when any transient it receives as a fresh value can fail, directly or further down. Such a transient has `try_get_<field>()` too, even when its own constructor cannot fail, and the first failure stops the build. A provider a field receives is not part of its chain: the code that calls the provider's `get` handles that error.
* **The container is not made fallible:** a transient is never built while the container is, since a singleton receives a provider, so a fallible transient never turns `new()` into `try_new()`. Only a fallible singleton does (§5.D).
* **Factories:** a fallible transient's `build_<field>` returns `Result<FieldType, Box<dyn Error + Send + Sync>>`, as a fallible singleton's does, unless it names `error` (below). A transient's factory receives each fresh value it needs already built, so a fallible dependency's error stops the build before the factory is called.
* **Refused, as for a singleton:** `build = default` with `fallible = true`, and a fallible leaf that `leaf_build = default` would build (§5.D).

#### Typed errors (`error = <Type>`)

A caller that must turn each failure into words of its own, such as "The server refused the password", should not downcast a `BuildError` and fall back to a generic sentence that a dependency added later would silently reach. A fallible transient may name its error type instead:

```rust
#[transient(context = &ServerChoice, fallible = true, error = OpenFailed, build = factory)]
session: Session,
```

The caller matches on what failed:

```rust
match shop.try_get_session(&choice) {
    Ok(session) => session.run(),
    Err(ShopSessionError::Session(failed)) => show(&failed.sentence),
}
```

* **The setting:** `error = <Type>`, a type written in full, on a fallible transient, made fallible by its own `fallible = true` or by `fallible = true` in the container's `field_defaults` (§2). What builds the field then returns `Result<T, Type>`, with that very error type, and a factory's `build_<field>` returns `Result<FieldType, Type>`. `error` on a transient that is not fallible, including one that says `fallible = false` under such a default, is refused at the field, and so are a bare `error`, one that is not a type the container can name (`impl Trait`, `_` or `Self` anywhere in it), and a second `error`.
* **What the type must be:** `Error + Send + Sync + 'static`, since the enum's `source()` returns it and the enum converts into `BuildError`. A type that is not, such as `String` or `anyhow::Error`, which are not `Error`, is rustc's own error about the missing trait, at the type `error` names; such a field leaves `error` out, and its getter returns `BuildError`.
* **The enum:** when every fallible field of a transient's value chain, itself included, names its `error`, the transient's `try_get_<field>()` and its provider's `get` return `Result<T, <ContainerName><Field>Error>`. The enum has the container's visibility and one variant for each fallible field of the chain, named after that field in PascalCase and holding that field's own error, in construction order, each field once. The enum and each variant carry a one-line doc comment. An error type more private than the container, such as a private `Jammed` beside a `pub` container, would make rustc's `private_interfaces` lint warn at the enum's variant, so snapfit allows that lint on the enum, as it does on the items that name a dispatched type (§7). A factory's `build_<field>` that names such an error, in the user's own `impl` of the factories trait, still warns, as for a dispatched type; the user may allow the lint on that `impl`. Code outside the error type's reach can match the variant without its error, as `Drawer(..)`, but binding the error, or matching it even with `_`, is rustc's error that the type is private. A field whose name in PascalCase is no identifier or is a keyword, such as `_1` or `self_`, and that would be a variant, is refused at the field, asking to rename it. Two fields of one chain whose names give the same PascalCase, such as `db2` and `db_2`, give two variants of the same name, which rustc reports as defined twice; and a user's own type with the enum's name, in the same module, is rustc's own error about a name defined twice. It is an enum even with one variant, so that a dependency that can fail, added later, adds a variant, and every exhaustive `match` on it stops compiling until it is handled.
* **It is an error:** the enum implements `Debug`, `Display`, with the sentence of `BuildError`, and `Error`, whose `source()` is the variant's error, and converts into `snapfit::BuildError` with `From`: the `BuildError` names the container and the variant's field, and its `source()` is the variant's own error, not the enum, so that code that does not match on it uses `?` as with `BuildError`, and can still `downcast` to the field's error type.
* **Otherwise `BuildError`:** when any fallible field of the chain names no `error`, the getter returns `snapfit::BuildError`. Going from the enum to `BuildError`, or back, changes the getter's type, so it is never silent.
* **Only on a transient, for now:** `error` on a singleton is planned, refused as not implemented yet, until `try_new()` can return a typed error.

#### `BuildError::downcast`

`BuildError::downcast::<E: Error + 'static>(self) -> Result<E, BuildError>` takes the field's own error back by value when it is an `E`, and gives the `BuildError` back otherwise, as `Box<dyn Error>::downcast` does. A `String` or `&str` error, boxed by `fallible = true` into a private error type, cannot be taken back this way; its words remain the `source()`'s `Display`.

### E. Async transients (`async = true`)

A value built afresh for every caller may need to wait while it is built, such as a session opened over the network for whichever server a user picks. Such a transient says `async = true`, and its getter is awaited ([#226](https://github.com/marlon-sousa/snapfit-rs/issues/226)):

```rust
#[container]
pub struct Shop {
    #[singleton]
    vault: Arc<Vault>,

    // Calls <Shop as ShopFactories>::build_session(inputs).await on every get
    #[transient(deps = [vault], context = &ServerChoice, async = true, build = factory)]
    session: Session,

    // Built once, at once: it receives the provider of session, and awaits it in its own methods
    #[singleton(deps = [session])]
    terminal: Arc<Terminal>,
}

let session = shop.get_session(&choice).await;
```

* **The getter keeps its name, as an `async fn`:** `get_<field>(&self, ...)`, or `try_get_<field>(&self, ...)` for a transient that can fail (§4.D), returns a future the caller awaits. The future borrows the container until it completes, so it is `Send` only when the container is `Sync`; a provider (below) can be moved into a task instead. Rust's convention keeps an async function's plain name, and a caller that forgets `.await` meets rustc's own error, which suggests adding it.
* **Asynchrony follows the value chain,** as failure does (§4.D): a transient's getter is async when the transient is async, by its own `async = true` or by the container's `field_defaults` (§2), or when a transient it receives as a fresh value has an async getter, at any depth. Such a transient writes `async = true` only when what builds it is itself awaited. A provider it receives is not part of its chain.
* **Providers:** a transient's provider keeps its name, `<ContainerName><Field>Provider`, and its `get` is an `async fn` exactly when the transient's getter is. Making a transient async therefore changes its provider's `get`, and every caller that does not await it stops compiling, so the change is never silent. A provider still owns clones of the singletons it needs, so it can be cloned into a task the caller spawns, and the future of its `get` is `Send` when building the transient is and the provider is `Sync`, as it is when the singletons it holds are (§4.B), since `get` borrows the provider until it completes; a borrowed context must be `Sync` for the same reason.
* **A singleton is never made async by a transient.** It receives the transient's provider, never a value (§4.A), so its constructor is called without waiting, and the container is not made async by it. It awaits the provider in its own async methods. An async singleton may also await a provider once in its own constructor; that keeps one value for good, but it is the user's own code and choice.
* **Who can await an async provider:** a sync singleton, in its async methods; an async singleton, there and in its constructor; a transient built by an async factory, while it is built; code outside the container, through `get_<field>_provider()`. A transient that receives the provider instead of a value, such as one built by a factory or one with a context of another type, is not made async by it: a sync factory can store the provider in the value it builds, but cannot await it. snapfit offers no blocking `get`, since it assumes no runtime.
* **Contexts are unchanged** (§4.C): a borrowed context is borrowed by the getter's future until it completes, and an owned one moves into it.
* **Built every way an async singleton is:** by its type's `new`, `build = constructor(<fn>)`, `build = factory`, `build = builder`, `leaf_build = constructor(<fn>)`, `implementation` and static dispatch, each awaited (§5, §7, §8). `build = default` cannot be awaited and is refused, as for a singleton.
* **Concurrent fresh values:** under `#[container(concurrent_build = true)]`, the fresh async values a transient's getter needs are built concurrently, and the first failure ends the build as §8 says.

---

## 5. Dependency Wiring & Factories

`snapfit` eliminates invasive domain macros entirely. Container wiring is declared centrally in the container definition, keeping all service structs 100% pure Rust.

Each field is built one way, which its `build` setting chooses. The value is a bare word, never a string, so that an editor can complete it:

| The field says | snapfit calls | How `deps` is passed | Where |
| :--- | :--- | :--- | :--- |
| no `build` | `Type::new(...)` | by position, in the order `deps` lists them | §5.A |
| `build = default` | `<Type as Default>::default()` | no `deps` are allowed | §5.A |
| `build = constructor(connect)` | `Type::connect(...)` | by position | §5.A |
| `build = factory` | `<Container as <ContainerName>Factories>::build_<field>(inputs)` | by name, through the inputs struct | §5.B |
| `build = builder` | `Type::builder().<dep>(...)....build()` | by name, one setter each | §5.C |

`Type` is the field's type, or `T` when the field holds `Arc<T>`, in which case the value is wrapped in `Arc::new`. The call of an async field is awaited, the builder's finish alone for `build = builder` (§8). A word that is none of these, such as `build = factroy`, is refused at the field, naming the ways the build accepts and suggesting `build = constructor(factroy)`. A quoted value, such as `build = "factory"`, is refused with the same value unquoted.

A container can say once how its leaves are built, among its field defaults (§2): `#[container(field_defaults(leaf_build = default))]` builds every field that has no `deps` and no `build` of its own as if it said `build = default`, which suits a project whose leaf types all derive `Default`. `leaf_build` takes the values a leaf can take, `default` or `constructor(<fn>)`; leaving it out is `constructor(new)`, the behaviour above. `leaf_build = constructor(<fn>)` builds each leaf exactly as `build = constructor(<fn>)` on that field would: awaited when the leaf is async, and returning a `Result` when it is fallible. `leaf_build = default` can do neither, so an async or fallible leaf it would build is refused at the field, as §2 says of a field that cannot follow a default ([#225](https://github.com/marlon-sousa/snapfit-rs/issues/225)). `leaf_build` only changes the default for leaves, such as from `new` to `default`: a field's own `build` always wins, so a leaf that says `build = constructor(sandbox)` is still built by `sandbox`; a field with `deps` is never affected; and every field still needs its `#[singleton]` or `#[transient]`. Any other value, such as `leaf_build = factory`, is refused at the setting. Until 0.4.0 it was written `#[container(leaf_build = ...)]`, a setting `#[container]` no longer knows (§0).

A field and a `deps` entry, label included, are named as Rust reads them: a raw identifier names the same field as the plain word, so `r#config` and `config` are one field, and messages name it without the `r#` ([#83](https://github.com/marlon-sousa/snapfit-rs/issues/83)). `gen`, which edition 2024 reserves, stays a name in a crate of edition 2021, for a field, a `deps` entry, its setter and a function a setting names. In a crate of edition 2024, where Rust's name for them is `r#gen`, `leaf_build = constructor(gen)` and the setter of a `deps` entry written `gen` without a label find them too, since snapfit writes the `r#` itself; every other name there is written `r#gen` ([#366](https://github.com/marlon-sousa/snapfit-rs/issues/366)).

snapfit's own words are read as Rust reads them too, so that a raw identifier means what the plain word means ([#262](https://github.com/marlon-sousa/snapfit-rs/issues/262)): the attributes, such as `#[r#singleton]`, `#[r#transient]`, `#[r#container]`, `#[r#static_dispatch_for(...)]`, `#[r#extend_static_dispatch(...)]` and `#[snapfit::r#static_dispatch]`; the names of their settings, such as `r#deps`, `r#build`, `r#implementation`, `r#concurrent_build` or `r#field_defaults(...)`, and of the settings inside `field_defaults`, such as `r#leaf_build`, `r#async` or `r#fallible`; the words of a build, such as `build = r#default` or `build = r#constructor(open)`, and the keys inside `builder(...)`, such as `r#start = begin`; `r#parent(...)` in `deps`; `std::r#sync::r#Arc<T>` in a field's type; and `r#Sized` in a `where Self:` bound of a dispatched trait's method or associated type. A dispatched type's name is read as a field's name is: `as r#Db` declares `Db`, which a field typed `r#Db` or `Db` and an `extend_static_dispatch(r#Db, ...)` all name, and messages name it without the `r#`. `#[r#dispatch(...)]` and `r#remote = <path>` are refused as the plain ones are. Messages name snapfit's words and settings without the `r#`, such as "leaf_build = factory cannot build the container's fields" for `leaf_build = r#factory`, and quote the user's own names as written; a setting's name that no setting has, such as `r#bulid`, is named without the `r#` too, as "#[singleton] has no setting 'bulid'; did you mean build?".

Where the user names a function in a field's `build = constructor(connect)`, the generated code calls it with the user's own token, keeping its position, so that an editor completing or hovering inside the attribute sees the type's real functions. The function a container's `leaf_build = constructor(open)` names is called at each leaf's type instead, so that rustc reports a type that lacks it, or whose function takes arguments, at each such field, and an editor no longer resolves it inside `leaf_build` ([#171](https://github.com/marlon-sousa/snapfit-rs/issues/171)).

### A. Standard Constructors (`::new`, `default`, `constructor(...)`)
For standard structs implementing `new(...)`, prerequisites are declared via `deps = [...]` and mapped in sequence:

```rust
#[container]
pub struct AppContainer {
    // Leaf singleton: calls Config::new()
    #[singleton]
    config: Arc<Config>,

    // Singleton with dependency: calls Database::new(config.clone())
    #[singleton(deps = [config])]
    db: Arc<Database>,

    // Transient: calls UserController::new(config.clone(), db.clone()) on each get
    #[transient(deps = [config, db])]
    controller: UserController,
}
```

A type whose constructor has another name is built with `build = constructor(<fn>)`, which takes the same `deps` in the same order, and a leaf whose type only implements `Default` with `build = default`:

```rust
#[container]
pub struct AppContainer {
    // Calls TaxRateTable::default()
    #[singleton(build = default)]
    tax_rates: Arc<TaxRateTable>,

    // Calls Database::connect(config.clone())
    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,
}
```

### B. Factories via the Generated Trait (`<ContainerName>Factories`)
Some dependencies need a hand-written way of being built: a constructor whose arguments are not the dependencies themselves, two dependencies of the same type that must not be swapped, or a field that holds a trait object (`Arc<dyn OrderStore>`), which has no constructor at all. A factory is that hand-written way. The container calls it instead of `Type::new(...)`.

1. Mark the field with `build = factory`:
   ```rust
   #[container]
   pub struct Shop {
       #[singleton]
       config: Arc<Config>,

       #[singleton(deps = [config])]
       read_db: Arc<Database>,

       #[singleton(deps = [config])]
       write_db: Arc<Database>,

       #[singleton(deps = [read_db, write_db], build = factory)]
       order_store: Arc<dyn OrderStore>,
   }
   ```

2. `#[container]` generates one trait for the container, `<ContainerName>Factories`, with one method for each factory field, and one inputs struct for each of those methods:
   ```rust
   pub trait ShopFactories {
       fn build_order_store(inputs: ShopOrderStoreInputs) -> Arc<dyn OrderStore>;
   }

   pub struct ShopOrderStoreInputs {
       pub read_db: Arc<Database>,
       pub write_db: Arc<Database>,
   }
   ```

3. Implement the trait on the container, taking the inputs by name:
   ```rust
   impl ShopFactories for Shop {
       fn build_order_store(inputs: ShopOrderStoreInputs) -> Arc<dyn OrderStore> {
           let ShopOrderStoreInputs { read_db, write_db } = inputs;
           Arc::new(SqlOrderStore::new(read_db, write_db))
       }
   }
   ```

* **Names:** the trait is `<ContainerName>Factories`. Each method is `build_<field>`, an associated function with no `self`, because the container does not exist yet while it is being built, and it returns the field's type exactly as declared, or a `Result` of it for a fallible field (§5.D). The method of an async field is an `async fn` (below). Each inputs struct is `<ContainerName><Field>Inputs`, the field's name in PascalCase (`order_store` gives `ShopOrderStoreInputs`).
* **Inputs by name:** the inputs struct has one `pub` field for each `deps` entry, with that dependency's name and the type of its container field, holding a clone of the singleton, or, for a transient, what §4.A says its dependent receives: a fresh value of it, or its provider, typed `<ContainerName><Field>Provider`. Each field of an inputs struct, its `context` field included (§4.C), carries a one-line doc comment. The method always takes the struct, even when the field has no `deps`, so that adding a dependency never changes its signature. The inputs are passed by name, not by position, because Rust does not check parameter names in a trait impl: a method whose two `Arc<Database>` parameters were swapped would compile. With a struct, a misspelt, missing or swapped name is a compile error.
* **`Self` names the container:** a field's type that writes `Self`, such as `Arc<Tag<Self>>`, means the container in its `build_<field>` method and in every inputs struct that holds it, as in the user's `impl ShopFactories for Shop` ([#296](https://github.com/marlon-sousa/snapfit-rs/issues/296), [#327](https://github.com/marlon-sousa/snapfit-rs/issues/327)).
* **The graph stays in `deps`:** a factory receives only what its `deps` names, so the construction order, the unknown-dependency and the cycle checks of §6 apply to it as to any field.
* **Visibility:** the trait and the inputs structs have the container's visibility.
* **One name per inputs struct:** two factory fields whose names give the same PascalCase, such as `db2` and `db_2`, generate the same inputs struct name, which rustc reports as defined twice; rename one of the fields.
* **Conditional Generation:** if no field of the container says `build = factory`, neither the trait nor any inputs struct is generated.
* **The compiler checks the rest:** forgetting the `impl`, leaving out a method, or returning the wrong type is rustc's own error about the trait. A missing `impl` is one error at each factory field, sync or async, however many places build it ([#227](https://github.com/marlon-sousa/snapfit-rs/issues/227)).
* **Transients:** a `#[transient(build = factory)]` field is built by its factory on every `get_<name>()` and every `get` of its provider. A transient with a context receives it as the inputs' `context` field (§4.C), and a fallible one returns a `Result`, of its `error` type when it names one (§4.D).
* **Async:** the method of an async field, singleton or transient, is `async fn build_<field>(inputs: <ContainerName><Field>Inputs) -> FieldType`, awaited by the container, and the user writes `async fn` in their `impl` too; the methods of sync fields stay plain `fn`s in the same trait. It is Rust's own `async fn` in a trait, with no crate such as `async_trait` and no boxing. The trait promises no `Send`: the container calls each method on its own type, so its future is `Send` exactly when the user's are. rustc does not raise its `async_fn_in_trait` lint inside the expansion of a macro from another crate, so the generated trait warns about nothing ([#227](https://github.com/marlon-sousa/snapfit-rs/issues/227)).
* **IDE Auto-Scaffolding:** in `rust-analyzer` or any LSP-enabled editor, typing `impl ShopFactories for Shop {}` offers an "Implement missing members" code action that writes each method's signature.
* **Absolute Zero Domain Pollution:** services, repositories and controllers remain plain Rust with no framework dependencies.

### C. Builders (`build = builder`)
Many types are built through a builder. No builder crate is required: any type works whose start function returns a value with the named setters and a finish method that returns the type, whether the builder is written by hand or generated by a crate such as `bon` or `typed-builder`. `build = builder` calls the type's builder, with one setter for each dependency, so the dependencies are passed by name and their order never matters:

```rust
#[container]
pub struct Shop {
    #[singleton]
    folder_files: Arc<FolderFiles>,

    #[singleton]
    memory_files: Arc<MemoryFiles>,

    // Calls Exporter::builder().disk(folder_files.clone()).memory(memory_files.clone()).build()
    #[singleton(deps = [disk = folder_files, memory = memory_files], build = builder)]
    exporter: Arc<Exporter>,
}
```

* **One setter per dependency:** `deps = [read_db, write_db]` calls `.read_db(...)` and `.write_db(...)`, each with a clone of the singleton, or with what §4.A says a transient's dependent receives: a fresh value, or the transient's provider.
* **Labels rename a setter:** `deps = [disk = folder_files]` calls `.disk(...)` with `folder_files`. A label is accepted only with `build = builder`; on any other field it is refused at the field, because a constructor or a factory has no setters to name.
* **Start and finish:** the chain starts with `Type::builder()` and ends with `.build()`, which must return the value itself. `build = builder(start = new_builder, finish = done)` names other functions for a builder that uses them; either can be given alone. Each takes a bare function name, like `constructor(...)`, once; any other setting or value inside `builder(...)`, and a setting given twice, is refused at the field.
* **Every name is shown inside the attribute:** the setters, the start and the finish are shown at the words of the attribute (the label, or the `deps` entry when there is none, and the `start`, `finish` or `builder` word), so that rustc's errors about them point inside the attribute and an editor completing there sees the builder's real methods. A name the user writes as a method's, a label or the function `start` or `finish` names, is the user's own token and keeps rustc's help for a misspelt name, such as "there is a method `disk` with a similar name". A name borrowed from a word written for something else, a `deps` entry without a label, or the `builder` word standing for `builder()` or `build()`, is snapfit's own token shown at that word: rustc's error points there, and suggests neither a similar name nor the arguments of a setter or finish that takes another number of them, edits of the word that would rewrite the setting instead of the method's name. rustc still suggests an edit inside the attribute for a `deps` entry that names a field of the builder rather than a method, such as surrounding the field access with parentheses or removing the arguments, which cannot be followed either, since rustc gives that help even inside a macro ([#222](https://github.com/marlon-sousa/snapfit-rs/issues/222)). A start function that takes arguments, such as `fn builder(port: u32)`, is rustc's own error at the start's token, the `builder` word or the function `start` names, with no edit suggested inside the attribute, since `builder(...)` takes no arguments to pass it ([#214](https://github.com/marlon-sousa/snapfit-rs/issues/214)). A setter's label or the function `finish` names whose method takes another number of arguments is rustc's own error at that name, with rustc's suggestion of the arguments inside the attribute, which cannot be followed: rustc ties that suggestion and the help for a misspelt name to the same token, and snapfit keeps the help, as agreed on #222. rustc 1.85 may still suggest an edit at every one of these tokens.
* **The compiler checks the rest:** an unknown or misspelt setter is rustc's own error. A missing or repeated setter is a compile error only with a typestate builder, such as those `bon` and `typed-builder` generate; a hand-written builder decides for itself what a missing setter means.
* **One setter, one entry:** two `deps` entries that pass different fields to the same setter, such as `[disk = folder_files, disk]`, are refused at the field, naming the setter. The same field passed twice to the same setter is refused as a repeated entry instead (§0), and one field passed to two setters is accepted.
* **Trait objects:** a trait-object field has no type to call `builder()` on. An `Arc<dyn Trait>` field that names its `implementation` (§5.E) calls the implementation's `builder()`; any other trait-object field with `build = builder` is refused with the trait-object error of §0.
* **Async:** an async field awaits only the finish: `Type::builder().<setter>(...).build().await`, the start and the setters staying sync. That is the shape of the builder crates that build async values: bon makes the finish of a `#[builder]` on an `async fn` async, and so does buildstructor; typed-builder and derive_builder build no async values ([#227](https://github.com/marlon-sousa/snapfit-rs/issues/227)). A builder whose start is async is not supported: snapfit cannot see that a start function is async, so the first method called on its future, its first setter or, with no `deps`, its finish, is rustc's own error, E0599, at the token the method's name comes from: a setter's label or `deps` entry, the `finish = ...` value, or the `builder` word when `finish` is left out, and rustc's suggestion to `.await` it there cannot be followed.
* **No dependency on a builder crate:** snapfit only writes the chain of calls. The builder crate, if any, is the user's own dependency.

### D. Fallible fields (`fallible = true`)
Reading a configuration file, opening a socket or checking a setting can fail without being async. A field whose constructor, builder or factory can fail says so with `fallible = true`, and the container is then built by `try_new()`, which returns the first failure instead of `Self`:

```rust
#[container]
pub struct AppContainer {
    // Calls ShopConfig::load(), which returns Result<ShopConfig, ConfigError>
    #[singleton(fallible = true, build = constructor(load))]
    config: Arc<ShopConfig>,

    // Calls Database::connect(config.clone()), which returns Result<Database, io::Error>
    #[singleton(deps = [config], fallible = true, build = constructor(connect))]
    db: Arc<Database>,

    // Infallible, as before: calls OrderService::new(db.clone())
    #[singleton(deps = [db])]
    orders: Arc<OrderService>,
}

use std::error::Error;

match AppContainer::try_new() {
    Ok(app) => serve(app.get_orders()),
    Err(error) => match error.source() {
        Some(cause) => eprintln!("{error}: {cause}"),
        None => eprintln!("{error}"),
    },
}
```

* **The setting:** `fallible = true` or `fallible = false`, a boolean value as the other settings take; leaving it out is `fallible = false`, unless the container's `field_defaults` say otherwise (§2). A bare `fallible`, and any value other than `true` or `false`, is refused at the field, asking for `fallible = true`.
* **What builds the field returns a `Result`:** `Type::new(...)`, `build = constructor(<fn>)`, the builder's finish method, or the factory, returns `Result<T, E>`, where `T` is what an infallible field's would return (`T` for an `Arc<T>` field, which is wrapped in `Arc::new` after it succeeds) and `E` is the user's own error, the type a transient's `error = <Type>` names (§4.D), or otherwise anything that converts into `Box<dyn Error + Send + Sync>`, such as any `Error + Send + Sync + 'static` type, `String` or `anyhow::Error`. A fallible field whose constructor or builder returns a plain value is a compile error that says the field is fallible, so what builds it must return a `Result`, not the plain type, with the label "this field is fallible"; it points at the field's `fallible` word, or at the field's name when the field is fallible by the container's `field_defaults` (§2), as an async field's `.await` does (§8). The words are the same either way: one check serves both. A `Result` whose error does not convert, such as `Result<T, ()>`, is rustc's own error about that conversion, at the same place. A `Result` whose value is not `T`, such as `Result<Settings, E>` for an `Arc<Config>` field, is rustc's own mismatched types error, which names both types, where its call is written, at the field's type, its `implementation` value, or the builder's `finish` value or `builder` word, for a singleton and a transient alike, async or not, where every place that builds it checks its value (§4.A, [#311](https://github.com/marlon-sousa/snapfit-rs/issues/311)). The services stay plain Rust: none of them names a snapfit type.
* **Factories:** the `build_<field>` method of a fallible field returns `Result<FieldType, Box<dyn Error + Send + Sync>>`, or `Result<FieldType, Type>` for a transient that names `error = <Type>` (§4.D), where `FieldType` is the field's type exactly as declared; `?` turns any error into that box inside the method, or, with `error = <Type>`, into that type through its `From`.
* **`try_new()` instead of `new()`:** a synchronous container with at least one fallible singleton generates `pub fn try_new() -> Result<Self, snapfit::BuildError>`, implements `snapfit::FallibleContainer`, and has no `new()`, no `Default` and no `Container`, which promise a container that cannot fail; an async one generates `pub async fn try_new()` with the same result, implements `snapfit::AsyncFallibleContainer`, and has no `new()` and no `AsyncContainer` (§8). A container with no fallible singleton generates exactly what it did before. The getters are the same in both: `get_<field>()` returns the value itself, because a container that exists has built every singleton. Only a fallible singleton makes a container fallible: a transient is never built with the container (§4.D).
* **The first failure stops the build:** fields are built in the order of §6, each after the fields it needs. When one fails, `try_new()` returns that failure; the fields already built are dropped, and the ones after it are never built. A concurrent build (§8) lets the builds already running finish before it returns.
* **`snapfit::BuildError`:** the generated code wraps the field's own error into a `BuildError`, because only it knows which field failed. Its message is a sentence, such as "snapfit could not build the field `db` of `AppContainer`"; `container()` and `field()` name them, without the `r#` of a raw identifier; and `source()` is the field's error, kept whole, so that it can be logged, or downcast to its own type when it is an error type. It is `Send + Sync + 'static`, and `#[non_exhaustive]`, so that later versions can add to it. A transient's `try_get_<field>()` returns the same `BuildError` (§4.D), and `downcast` takes the field's own error back by value.
* **`leaf_build`:** a fallible field with no `deps` and no `build` of its own is built by the container's `leaf_build` like any leaf: `leaf_build = constructor(<fn>)` calls `<fn>`, which then returns a `Result`, and `leaf_build = default`, which cannot fail, is refused at the field, as §2 says of a field that cannot follow a default. Until 0.4.0, a fallible leaf was refused under any `leaf_build` but `constructor(new)`.
* **Refused:** `build = default` with `fallible = true`, because `Default::default()` cannot fail; a fallible leaf that `leaf_build = default` would build, as above; and `error = <Type>` on a singleton, planned and refused as not implemented yet. A transient may be fallible, with a getter of its own, `try_get_<field>()` (§4.D).
* **Async containers:** a fallible field of an async container is wrapped into a `BuildError` the same way, after its `.await` when it is async, and the async `try_new()` returns it (§8).

### E. Fields typed as their trait (`implementation = <Type>`)
A field can be the trait itself, `Arc<dyn PaymentGateway>`, and name the type the container builds for it. Swapping the implementation is then that one word, and the field, its getter, and what every dependent receives keep their types:

```rust
#[container]
pub struct ShopContainer {
    // Calls Arc::new(StripeGateway::new()), seen as Arc<dyn PaymentGateway>
    #[singleton(implementation = StripeGateway)]
    payments: Arc<dyn PaymentGateway>,

    // OrderService::new takes Arc<dyn PaymentGateway>
    #[singleton(deps = [payments])]
    orders: Arc<OrderService>,
}
```

* **The setting:** `implementation = <Type>`, a type written in full, such as `StripeGateway` or `Cache<Order>`, also when a `macro_rules!` passes it as `$t:ty`. It names one type: a value in square brackets is refused, asking for `implementations`, with an s.
* **`Self` names the container:** an implementation that writes `Self`, such as `implementation = Pg<Self>`, in `implementations` or in `extend_static_dispatch`, and a trait argument in `static_dispatch_for`, such as `Keeper<Self> as Keepers`, mean the container, in the dispatched type's alias and its checks too, which are written outside the container ([#327](https://github.com/marlon-sousa/snapfit-rs/issues/327)).
* **`implementations = [<Type>, ...]`:** the variants a factory may return, on a field of a dispatched type built by `build = factory` (§7). It is always a list, even of one, of types written in full as `implementation` takes them, also when a `macro_rules!` passes the whole list or any of its types. A value that is not one pair of square brackets with nothing after them is refused, asking for `implementation` for a single type the container builds, and so are an empty list, each entry that is not a type, as for `implementation`, a second `implementations`, and `implementations` beside `implementation`. On a field of no dispatched type, such as `Arc<dyn Trait>`, and on a dispatched field without `build = factory`, it is refused at the field, asking for `implementation`. A bare `implementation`, an empty one, one in parentheses or in quotes, a type that is no type the container can name or call a constructor of (`impl Trait` or `_` anywhere in it, or a trait object), any other value, and a second `implementation`, are refused at the field, each with every other problem the field has.
* **Which fields take it:** a field typed `Name` or `Arc<Name>`, for a name its container's `static_dispatch_for` declares, which holds the implementation as a variant (§7), and otherwise only a field typed `Arc<dyn Trait>`, through any of the paths of `Arc` that §3 reads and with any bounds on the trait object (`Arc<dyn PaymentGateway + Send + Sync>`). Any other field whose type holds no trait object, one that holds its trait object in anything but an `Arc` (`Box<dyn Trait>`, `Arc<Archive<dyn Trait>>`), and one that keeps its trait object deeper in its type (`Arc<Controller<Arc<dyn Trait>>>`), are refused at the field: the first is built as it is, the second has no single place to put the implementation, and the third is built by its own constructor, which takes the trait object from another field.
* **How it is built:** everything else about the field stays as it is. `build` is read as for an `Arc<T>` field whose `T` is the implementation: its `new` taking `deps` in order, `build = default`, `build = constructor(<fn>)`, or `build = builder`, awaited when the field is async (§8), and `leaf_build` applies to it as a leaf. The value is then wrapped in `Arc::new` and converted to the field's trait object, or, for a dispatched field, wrapped in its variant and then in `Arc::new` when the field is an `Arc` (§7), where an implementation that does not implement the trait is rustc's own error, at the type `implementation` names. What builds it returns the implementation itself, once awaited for an async field: another type, even one that implements the trait too, is rustc's own error that the types are mismatched, at the type `implementation` names, or, for a builder, at its `finish = ...` value, or at the `builder` word when `finish` is left out, once for each field, on a sync field ([#310](https://github.com/marlon-sousa/snapfit-rs/issues/310)) as on an async one ([#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)). The `Arc::new` the macro writes is not linted by clippy as the user's code, so an implementation that is not both `Send` and `Sync` meets no `arc_with_non_send_sync`, just as a field typed `Arc<T>` meets none. `fallible = true` works as §5.D says, and so does `#[transient]`, which builds a new `Arc` for every get. `build = factory` beside `implementation` is refused, because a factory returns the field itself and has no implementation to call; on a dispatched field the message asks for `implementations` instead (§7). When a field names an implementation built by a call that returns a `Result` or an `Option` the field does not take, once awaited when the field is async, by its `new`, a constructor, its `leaf_build` or a builder, whether or not the field is fallible, it is rustc's "mismatched types" at the `implementation` value, or at the `finish` value for a builder, or at the `builder` word when `finish` is left out, one error for each such field, with no edit suggested after `#[container]`, such as an `.expect`, and, on rustc 1.97, no `.await` ([#283](https://github.com/marlon-sousa/snapfit-rs/issues/283), [#37](https://github.com/marlon-sousa/snapfit-rs/issues/37) for an async field).
* **What does not change:** the getter returns the field's type exactly as declared, `Arc<dyn Trait>`, and every dependent, factory inputs included, receives a clone of that `Arc`. A dispatched field does the same with its own type (§7).

---

## 6. Compile-Time Graph Checks & Diagnostics

Because all dependencies and their prerequisites are declared within the struct, the procedural macro checks the whole graph at compile time:

1. **Construction order:** Each field's `deps = [...]` names the fields it needs. The macro visits the fields in the order they are declared and builds each one after the fields it needs, so the construction order follows the declaration wherever the graph allows it. Declaring a field before the fields it needs is allowed. A concurrent build (§8) starts each singleton as soon as the singletons it needs are built, so that singletons that need nothing of each other overlap; it still never builds a field before what it needs.
2. **Unknown dependencies:** A `deps` entry that names no field of the container is refused. Each field gets one error, which names each unknown entry once, even one the field lists twice, says "unknown dependency" for one and "unknown dependencies" for several, and lists every field the container can wire, or, when there is none, says in words that the container has no other field it can depend on ([#312](https://github.com/marlon-sousa/snapfit-rs/issues/312)).
3. **Cycles:** A field that needs itself, directly or through other fields, is refused. The message reads as a sentence, without arrows, so that a screen reader speaks it naturally, and it points at the first field of the cycle in declaration order:

```text
error: dependency cycle: service_a depends on service_b, which depends on service_a
  --> src/main.rs:12:5
   |
12 |     #[singleton(deps = [service_b])]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A field that needs only itself reads `dependency cycle: service_a depends on itself`. A singleton that takes a transient's provider needs every singleton that provider holds (§4.B), so a provider that leads back to the singleton is a cycle like any other.

4. **Every problem at once:** The macro reports every problem it finds in one compile, each as its own error pointing at the field it is about (its snapfit attribute, or the setting of it the problem is about, or its name when it has none), at the setting of `#[container]` it is about, or at the container's name when neither is at fault. Problems found while reading the fields, such as a missing lifecycle attribute or a quoted function name, are reported together; a field that carries more than one lifecycle attribute, such as `#[singleton]` beside `#[transient]`, is refused for it, told which it has and to keep one, as in "field 'config' has both #[singleton] and #[transient]; keep one", or "field 'config' has #[singleton] more than once; keep one" when they are all the same, beside every problem of each of those attributes and of its settings, each read as if it were the field's only one and pointing at that attribute, or at its setting when the problem is about one, so that the same mistake in two of them shows twice, also when a macro passes each attribute whole, such as `$(#[$attribute])*`; two errors in the same words that point at the same tokens of a macro, such as a problem about the attribute in `$(#[singleton($settings)])*`, which points at that pattern, show once, since the compiler merges them; the rules of the declaration, such as a singleton's `context`, wait until the field declares one lifecycle ([#297](https://github.com/marlon-sousa/snapfit-rs/issues/297)); once every field reads, the unknown dependencies, cycles, refused features and other rules of the declaration are reported together. A value meant as a type, of `context`, `error`, `implementation`, an entry of `implementations` or of `extend_static_dispatch`, that syn cannot read even inside a group or among generic arguments, such as `(a b)` or `HashMap<u8, Vec<(a b)>>`, is refused as not a type, beside the other problems, and a comma among angle brackets stays inside the value when its last token closes them, so that `a < b, fallible = maybe` still leaves `fallible` readable; an empty entry of `extend_static_dispatch`'s list is refused beside the other entries' problems ([#215](https://github.com/marlon-sousa/snapfit-rs/issues/215)). The struct is kept as written, without snapfit's attributes, so that the compiler adds no follow-on errors about a missing type. A problem of a dispatch attribute points at that attribute, and each type whose `static_dispatch_for` reads as far as its trait and its name is still written, holding the implementations that the fields and extensions that read give it, or standing for `()` when they give it none, so that the fields that name it raise no error of their own.
5. **Quoted as written:** a message that quotes a type or a value, such as an `implementation`, a `context` or a `build`, writes it as the user wrote it, on one line: a path's `::` and a turbofish without spaces (`Vec::<u8>::new`), generic arguments in the order written, a lifetime after a type included (`Foo<u8, 'b>`), an operator in an array's length or a const block with its spaces (`[u8; 2 * 2]`, `{ 1 < 2 }`, `{ a && b }`), a reference, a pointer, a `?Sized` bound and an attribute's `#` against what they apply to, a closure's bars, a range and a `?` after a value as Rust writes them, and a literal unchanged ([#314](https://github.com/marlon-sousa/snapfit-rs/issues/314), [#315](https://github.com/marlon-sousa/snapfit-rs/issues/315), [#321](https://github.com/marlon-sousa/snapfit-rs/issues/321), [#324](https://github.com/marlon-sousa/snapfit-rs/issues/324), [#328](https://github.com/marlon-sousa/snapfit-rs/issues/328), [#329](https://github.com/marlon-sousa/snapfit-rs/issues/329)).
6. **Only what the build accepts:** snapfit's own advice on what to write offers only what the build in use accepts, and never a planned feature. On the stable build it offers no unstable feature: a field with no snapfit attribute reads `field 'config' has no snapfit attribute; add #[singleton] to have the container build it once, or #[transient] for a fresh value on every get`. A feature the user wrote is still named when it is refused, such as `parent` being planned. So does the refusal of a misspelt or unknown setting, which offers only settings that work where it is written (§2).

---

## 7. Static dispatch (`static_dispatch_for`)

A trait object, `Arc<dyn Database>`, reaches its implementation through a vtable. Static dispatch reaches it through a `match` over a closed list: one type stands for every implementation on the list, and each call matches the variant it holds and calls that implementation directly, a call the compiler can inline. Every dependent receives that one type and calls the trait on it, without a `match` of its own, and a test can build any variant itself, including one no field injects ([#41](https://github.com/marlon-sousa/snapfit-rs/issues/41)).

### User code

```rust
// db.rs: the trait, marked once where it is defined
#[snapfit::static_dispatch]
pub trait Database {
    fn find(&self, id: u32) -> Option<Order>;
}

pub struct MySql { /* ... */ }
pub struct Postgres { /* ... */ }
pub struct Mock { /* ... */ }
// impl Database for MySql, for Postgres and for Mock, as usual

// container.rs
#[container]
#[static_dispatch_for(Database as Db)]
#[cfg_attr(test, extend_static_dispatch(Db, [Mock]))]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,

    #[singleton(implementation = MySql)]
    orders_db: Arc<Db>,

    #[singleton(implementation = Postgres, deps = [config], build = constructor(connect))]
    reports_db: Arc<Db>,

    // Orders::new takes Arc<Db>, and calls self.db.find(id)
    #[singleton(deps = [orders_db])]
    orders: Arc<Orders>,
}

// a test builds the variant it needs, with no container
#[test]
fn total_reads_the_order() {
    let orders = Orders::new(Arc::new(Db::of(Mock::with_order(7, 30))));
    assert_eq!(orders.total(7), 30);
}
```

### The trait: `#[snapfit::static_dispatch]`

The container's macro sees only the container, never a trait's methods, so the trait itself carries `#[snapfit::static_dispatch]`, written once where it is defined. Written more than once, as `static_dispatch` through any path, such as `#[static_dispatch]` or `#[di::static_dispatch]`, or under a `cfg_attr` that holds, each mark after the first is refused at that mark, saying that the trait carries the attribute more than once and to keep only one ([#165](https://github.com/marlon-sousa/snapfit-rs/issues/165)); the last mark still dispatches the trait, and reports the trait's other problems once. A mark imported under another name, such as `use snapfit::static_dispatch as sd;` then `#[sd]`, cannot be told from another attribute, so a second one is rustc's own error for impls written twice; and any other attribute named `static_dispatch` is taken for a mark. Its one setting is `crate = <path>`, as on `#[container]` (§2), such as `#[di::static_dispatch(crate = di)]`: the impls it writes reach snapfit's dispatch types through that path, and a container that dispatches the trait gives its own `crate` setting. It implements the trait for snapfit's dispatch types, in the trait's own module, so that every type its methods name is in scope. The implementations stay plain types with a plain `impl`.

* **Which trait:** the one `static_dispatch_for` names, and every supertrait it has, because Rust asks the dispatched type to implement each of them, even one whose methods are never called. A supertrait of the same crate carries the attribute too. Without it, the trait's attribute refuses it in words at the supertrait, saying that snapfit cannot dispatch it statically because it is not marked or is a trait of another crate, and asking for the attribute ([#163](https://github.com/marlon-sousa/snapfit-rs/issues/163)); a container that dispatches the trait is then refused at its `static_dispatch_for` as below. `Send`, `Sync` and `Sized` need nothing, and neither do `Clone` and `Debug`, which the dispatch types implement whenever every implementation on the list does. Any other supertrait of another crate, such as `Display` or `PartialEq`, cannot be implemented for the dispatched type, because of Rust's orphan rule, so a trait that has one cannot be dispatched statically, and is refused at that supertrait in the same words, which also ask to dispatch the trait dynamically. It can be dispatched dynamically (§5.E) only when a trait object can hold it, as one with `Display` can and one with `PartialEq` cannot. A trait of another crate cannot carry the attribute, and a local subtrait of it does not help, because the dispatched type would also have to implement the other crate's trait, which Rust's orphan rule forbids. Such a trait is dispatched dynamically (§5.E), or through a local trait that copies the methods it needs, which each implementation implements by calling the other crate's trait.
* **What a trait may hold:** methods taking `self`, `&self` or `&mut self`, also written `mut self`, `self: Self`, `self: &Self` or `self: &mut Self`, with any arguments, generic methods, `impl Trait` arguments, `async fn`, `where Self: Sized` and lifetime bounds on `Self` such as `where Self: 'a`, default methods, which are forwarded so that an implementation that overrides one is the one called, a method whose only return is `Self`, which is built back into the variant it came from, associated types, and type parameters and lifetimes of the trait itself (`Store<T>`). A method under `#[cfg]`, or under a `#[cfg_attr]` that can write a `cfg`, such as `#[cfg_attr(test, cfg(feature = "mocks"))]`, is forwarded under the same `cfg`, or under a `cfg_attr` with the same condition that writes only its `cfg` and `cfg_attr`, so that the forwarding method exists exactly when the trait's does, and carries no attribute an impl's method may not, such as `deprecated`, but keeps the lint levels the trait's method or associated type sets, `deprecated` as `allow(deprecated)` (§3, "Lints the user forbids"); this holds too when a `macro_rules!` passes the condition or the `cfg` ([#156](https://github.com/marlon-sousa/snapfit-rs/issues/156)), and when the `cfg` or `cfg_attr` is written as a raw identifier, `r#cfg` or `r#cfg_attr` ([#258](https://github.com/marlon-sousa/snapfit-rs/issues/258)).
* **Associated types:** every implementation on a list gives each associated type the same type. One that differs is refused where the container checks the list, as below.
* **What it refuses:** each at the item it is about, with every other problem of the trait:
  * a method with no receiver, such as `fn create() -> Self`, because no value says which implementation to call;
  * an associated const, because the implementations could disagree;
  * a receiver other than `self`, `&self` or `&mut self`, such as `self: Box<Self>` or `self: Pin<&mut Self>`;
  * a generic associated type, such as `type Rows<'a>`, which snapfit does not forward;
  * `Self` anywhere in a method's signature other than its receiver, its whole return type, `Self::` paths and `where Self: Sized`, such as an argument `other: Self` or a return `Option<Self>`, because two values could hold different variants;
  * a method that bounds `Self` by a trait other than `Sized`, such as `where Self: Clone`, because snapfit cannot promise the bound of every implementation on the list; the message asks for the bound to go, or to become a supertrait;
  * an associated type that names `Self` in its bounds, such as `type Twin: PartialEq<Self>`, because the bound would be about the dispatched type rather than about each implementation, and one whose `where` clause bounds `Self` by anything but `Sized`, such as `type Pair where Self: Clone` or `type Kept where Self: 'static`, because the type each impl gives it is the first implementation's, which the bound does not reach; a lifetime bound on `Self` is forwarded on a method only, and a generic associated type is refused as generic alone;
  * an associated type under `#[cfg]` or `#[r#cfg]`, or under a `#[cfg_attr]`, raw or not, that can write a `cfg`, because the bound that makes every implementation agree on it is written for every build;
  * a return type that is `impl Trait`, because each implementation returns its own type; the message asks for a named type, such as `Box<dyn Iterator<Item = Order>>`;
  * a macro called among the trait's items, such as `sources!();`, because snapfit cannot see the items it writes; each call is refused at its own line, also when the same macro is called twice;
  * `Self` in the trait's own bounds, refused at them ([#158](https://github.com/marlon-sousa/snapfit-rs/issues/158)): in a supertrait anywhere but a `Self::` path, such as `trait Ranked: Ordered<Self>`, and in the trait's parameters or `where` clause anywhere at all, `Self::` paths included, such as `trait Store<T> where T: Into<Self>`, `trait Store<T: Into<Self>>` or `trait Rows where Self::Row: Clone`, because the bound would be about the type that dispatches the trait rather than about each implementation. A bound on `Self` itself that names `Self` nowhere else, such as `where Self: Clone`, is a supertrait by another name, and is accepted as one, and so is a supertrait that names a `Self::` path, such as `trait Store: Holder<Self::Item>`, which rustc checks for the dispatch types without snapfit's words;
  * an `unsafe trait`, refused at its `unsafe`, because snapfit cannot promise that the trait's contract holds for its dispatch types. An `unsafe fn` of a safe trait is forwarded, its call written in an `unsafe` block, since its caller keeps the promise the implementation's own `unsafe fn` asks for.
* **Where it goes:** on a trait, with no arguments but `crate = <path>`, given once. On any other item it is refused. Each argument is refused at that argument, and every refused argument is reported in the same compile, beside the trait's own problems ([#169](https://github.com/marlon-sousa/snapfit-rs/issues/169)): `remote = <path>` as planned ([#140](https://github.com/marlon-sousa/snapfit-rs/issues/140), §0); a quoted `crate`, such as `crate = "snapfit"`, or one that is not a path, such as `crate = 3`, `crate` with no value, and every `crate` after the first, whatever its value, in the words `#[container]` gives the same mistake (§2); and any other argument, such as `inline`, with a message naming `crate`, given once, as the one setting it takes.

### The container: `static_dispatch_for` and `extend_static_dispatch`

```rust
#[container]
#[static_dispatch_for(Database as Db)]
#[extend_static_dispatch(Db, [Sqlite])]
#[cfg_attr(test, extend_static_dispatch(Db, [Mock1, Mock2]))]
pub struct Shop { /* ... */ }
```

* **`static_dispatch_for(<Trait> as <Name>)`** declares the dispatched type: the trait, as a path with any type arguments (`Store<Order> as Orders`), where `Self` names the container (§5.E), and the name the fields and the dependents write, a bare identifier. It is required: the container never deduces a dispatched type, so that a misspelt type or one that already exists is not taken for one. A container may declare several, each with a name of its own. It takes nothing after the name: any setting there, such as `extra = [...]`, is refused at the attribute, offering `implementation` on a field and `extend_static_dispatch`. A missing `as <Name>`, a name written as a path, and a name declared twice in one container are refused at the attribute. Two containers in one module that declare the same name generate two items of that name, which rustc reports as defined twice; rename one of them. `static_dispatch_for` must hold in every build. Under a `cfg_attr` whose condition is false, the container never sees it: a field with `implementation` is then refused as §5.E says, and every use of the name, the field's own type included, is rustc's own error for a type it cannot find.
* **What the type holds:** the implementations named by `implementation =` and `implementations = [...]` on the fields typed `Name` or `Arc<Name>`, a list's in the order written, in the order of the fields, then those of every `extend_static_dispatch(Name, [...])` present in the build. Each is a type written in full, as `implementation` takes it (§5.E). A type named more than once counts once. Sameness is decided by how the type is written, since the macro runs before Rust resolves names, apart from the `r#` of a raw identifier, so that `r#Mock` and `Mock` are one entry ([#272](https://github.com/marlon-sousa/snapfit-rs/issues/272)), from parentheses around a type, so that `(Mock)` and `Mock` are one entry ([#361](https://github.com/marlon-sousa/snapfit-rs/issues/361)), and from a `self::` that starts any of its paths: `Mock` and `self::Mock`, and `Cache<Order>` and `Cache<self::Order>`, are one entry, which keeps the spelling it is first written with, but `Mock` and `crate::shop::Mock` are two, and `<Name>::of` then cannot choose between them, which rustc reports as type annotations it needs, at the `implementation` of each field whose value it wraps ([#156](https://github.com/marlon-sousa/snapfit-rs/issues/156)); write each type one way, such as by importing it once with `use`. Inside a function that declares a type of the same name, `Mock` is the function's and `self::Mock` the module's, two types that snapfit cannot tell apart: the generated code checks that each other spelling of an entry names the type the entry holds, and when it does not, the container is refused at that spelling, saying that the two are written as one implementation but are two different types, and to name the module's type through `crate::`. A list of one implementation is allowed, such as a production build whose only other implementation is a mock added under `cfg(test)`. A list with none, such as a build whose only field of the type has `build = factory` with no `implementation` and whose mocks are added under `cfg(test)`, is refused at `static_dispatch_for`, offering `implementation` on a field, `implementations` beside `build = factory`, and `extend_static_dispatch`. A declared name that no field writes is accepted while its list is not empty, so that factories and tests can use it.
* **`extend_static_dispatch(<Name>, [...])`** adds implementations to a type the same container declares. Written as it is, it adds them to every build, such as an implementation that only a test or a factory of another container builds. Under a condition, it adds them to the builds where the condition holds: `#[cfg_attr(test, extend_static_dispatch(Db, [Mock]))]`. Rust removes the attribute where its condition is false before the container sees it, so the mocks, which can themselves be `#[cfg(test)]` types, exist only in test builds. Several may extend one type, and they only add. A missing list is refused, and an empty one adds nothing. A name the same container does not declare is refused, naming those it declares. Tests under `tests/` build the library without `cfg(test)`, so they extend under a feature instead, such as `cfg_attr(feature = "mocks", ...)`.
* **Where they go:** under `#[container]`, which reads and removes them, as it does `#[singleton]`. Written above `#[container]`, they are an attribute rustc cannot find, which it reports; snapfit, which receives every attribute of the struct, reads them too and reports what it finds, such as a type that holds no implementation; and an `extend_static_dispatch` under a `cfg_attr` whose condition is false is removed by Rust with no error, while the builds where the condition holds report it.
* **The generated name:** `<Name>` is a type alias with the container's visibility, declared next to the container, and the only name snapfit generates for it. Its doc comment names the trait and `<Name>::of`, so that a crate that denies `missing_docs` accepts it ([#156](https://github.com/marlon-sousa/snapfit-rs/issues/156)). It stands for one of snapfit's dispatch types, whose shape is not part of the API: code names `<Name>`, builds a value with `<Name>::of(value)`, and calls the trait on it. An implementation more private than the alias, such as a test-only `Mock` beside a `pub` container, makes rustc's `private_interfaces` lint warn wherever a public item names the alias. snapfit allows that lint on each item it generates that names a dispatched type: the alias, the getter of a dispatched field, its `build_<field>` method in the factories trait, its field in an inputs struct, the getter of a dispatched transient, and its provider's `get`. The user's own public items that name the alias still warn unless every implementation is at least as visible. Examples are a `pub fn new(db: Arc<Db>)` and the `build_<field>` methods of the user's `impl` of the factories trait. The user may allow the lint on them, as on that `impl`. A dependent generic over the trait names no implementation. Code outside the implementation's reach that handles a value of the alias, such as a getter called from another module, is refused by rustc as using a private type, so a private implementation suits code inside the module that can see it, such as its tests.
* **`<Name>::of(value)`** wraps an implementation into its variant. It accepts only a type on the list; any other is a compile error, set through `#[diagnostic::on_unimplemented]`, whose message names the type and says that it is not one of the implementations the dispatched type holds. The list itself is the one `static_dispatch_for` and its extensions write, and no other crate can add to it: the traits through which `of` finds a variant are sealed ([#159](https://github.com/marlon-sousa/snapfit-rs/issues/159)).
* **The checks at the attribute:** the type implements the trait, which fails, at the trait in `static_dispatch_for`, in snapfit's words rather than rustc's, whose error names snapfit's dispatch types: the message says that the dispatched type cannot dispatch the trait, because the trait, or one of its supertraits, is not marked `#[snapfit::static_dispatch]`, an implementation on its list does not implement it, or the implementations disagree on an associated type, and asks for the attribute and for one type for each associated type ([#163](https://github.com/marlon-sousa/snapfit-rs/issues/163)), with no note from rustc about another trait of the same name, even when the same implementation passes the check of another dispatched type ([#166](https://github.com/marlon-sousa/snapfit-rs/issues/166)); each implementation implements the trait, which fails with rustc's own error pointing at the field or the list that names it; and each other spelling of an implementation, with or without `self::`, names the type the list holds, refused in snapfit's own words at that spelling.
* **Not without the prelude:** under `no_implicit_prelude`, on the crate or on a module, a container with a `static_dispatch_for`, and a dispatched trait with a supertrait, are rustc's error that it cannot find `diagnostic`, at `#[container]` and at `#[snapfit::static_dispatch]`, because rustc finds the `#[diagnostic::on_unimplemented]` that carries snapfit's words only through the prelude; dynamic dispatch, `Arc<dyn Trait>`, compiles there ([#371](https://github.com/marlon-sousa/snapfit-rs/issues/371)).

### The fields

A field's type decides how it is dispatched, so one container can hold both kinds, even for the same trait:

| Field's type | Dispatched | `implementation = X` |
| :--- | :--- | :--- |
| `Arc<dyn Database>` | Dynamically, through the trait object (§5.E) | Builds X and hands it out as the trait object |
| `Db` or `Arc<Db>`, through any of the paths of `Arc` that §3 reads, where `Db` is a name this container's `static_dispatch_for` declares | Statically | Builds X and wraps it in X's variant, then in `Arc::new` when the field is an `Arc` |
| Any other type | Not dispatched | Refused, as §5.E says |

* **With `implementation = X`:** X is built as §5.E says, by its `new` taking `deps` in order, `build = default`, `build = constructor(<fn>)` or `build = builder`, with `leaf_build` and `fallible = true` as for any field, then wrapped in its variant, and in `Arc::new` when the field is an `Arc`, as for any field (§3): snapfit adds no `Arc` the field does not declare. A field typed `Db` holds the value itself, and every dependent receives a clone of it, so every implementation on the list must then be `Clone`, or rustc says which is not. Each field states its own implementation's needs, so the variants never have to agree on their `deps`.
* **With `build = factory`:** the factory returns the field's type, `Name` or `Arc<Name>`, and chooses the variant while the program starts, such as `Arc::new(Db::of(Postgres::connect(&inputs.config)))`. Its `implementations` lists the variants it may return, always as a list, even of one: `#[singleton(deps = [config], build = factory, implementations = [Postgres, Sqlite])]`. They join the type's list like any field's, so a factory can return any variant on that list, also one another field or an extension adds, and `implementations` may be left out when the list already holds every variant the factory returns. Its `deps` are every input of every variant it may build, and the container builds all of them, also those the chosen variant does not use. A dependency that is costly to build, such as one that opens a connection, is better built by the factory itself, from a setting.
* **Refused at the field:** a field typed `Name` or `Arc<Name>` with neither `implementation` nor `build = factory`, asking for one of them; `implementations` without `build = factory`, asking for a factory or for `implementation`; `implementation` beside `build = factory`, asking for `implementations = [X]`; and a field typed with a path that ends in a declared name, such as `Arc<crate::shop::Db>`, asking for the name as declared.
* **What does not change:** the getter returns the field's type as declared, and every dependent, factory inputs included, receives a clone of it. `#[transient]` builds a new value for every get, as §4 says.

### What it costs, and when to choose dynamic dispatch

* **A closed list:** adding an implementation means a field or an extension names it, and the container is compiled again.
* **Size:** a value of the type is at least as large as its largest implementation. It is kept as the field declares it: in an `Arc`, it is shared as a dynamic one is; as a value, every dependent receives a clone.
* **Naming the type:** a dependent that takes `Arc<Db>` names the container's alias, so it depends on the module that declares the container. A dependent generic over the trait, such as `Orders<D: Database>`, does not, and accepts the dispatched type and any single implementation alike.
* **Dynamic dispatch instead:** a trait of another crate, or a set of implementations that is open, such as plugins, uses `Arc<dyn Trait>` (§5.E), which needs no attribute on the trait, when a trait object can hold the trait. Of what static dispatch refuses, a trait object accepts only other receivers, such as `self: Box<Self>`, a supertrait of another crate that a trait object can hold, such as `Display`, and a refused method or generic associated type bounded by `where Self: Sized`, which the trait object leaves out. A trait with anything else static dispatch refuses has no dispatched form: its field holds one implementation, named by its type or returned by a factory.

---

## 8. Asynchronous Containers (`async = true`)

For applications where databases, message brokers, and clients require asynchronous setup, a field says that what builds it is awaited, and the container awaits it once, at boot ([#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)).

### Philosophy: Eager Async Boot, Synchronous Getters
* **`AppContainer::new().await`** handles all async setup at boot, each singleton after the ones it needs.
* **The getters of singletons stay synchronous, non-blocking, and instant**, on every container, since the container exists only once every singleton is built. Only an async transient's getter is awaited (§4.E).
* **No runtime is assumed:** nothing snapfit writes depends on tokio or any other runtime; the container's future runs on whichever the application uses.

```rust
#[container]
pub struct AppContainer {
    // Synchronous leaf dependency: Config::new()
    #[singleton]
    config: Arc<Config>,

    // Asynchronous constructor: Database::connect(config).await
    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    // Asynchronous constructor: PaymentGateway::start(config).await
    #[singleton(deps = [config], async = true, build = constructor(start))]
    payment: Arc<PaymentGateway>,

    // Synchronous dependency depending on async db: UserService::new(db)
    #[singleton(deps = [db])]
    user_service: Arc<UserService>,
}

let app = AppContainer::new().await;
let users = app.get_user_service();
```

### The setting: `async = true`
* **A boolean value,** as `fallible` takes: `async = true` or `async = false`; leaving it out is `async = false`, unless the container's `field_defaults` say otherwise (§2). A bare `async`, and any value other than `true` or `false`, is refused at the field, asking for `async = true`.
* **It means that what builds the field is awaited:** its type's `new`, its `build = constructor(<fn>)`, its factory's `build_<field>` (§5.B), its builder's finish (§5.C), its `implementation`'s constructor (§5.E), including on a statically dispatched field (§7), or, for a leaf, the function the container's `leaf_build = constructor(<fn>)` names (§5). `build = default` cannot be awaited, and is refused on an async field.
* **Fallible and async combine:** an async field with `fallible = true` returns a `Result` from what it awaits, as §5.D says.
* **What is awaited must be a future:** what builds an async field and returns no future, such as a plain `fn connect() -> Self` under `async = true`, or a builder whose finish is not `async`, is rustc's own error, "`Database` is not a future", at the field's `async` word, or at the field's name when the field is async by the container's `field_defaults` ([#37](https://github.com/marlon-sousa/snapfit-rs/issues/37)); for a transient, once, however many places build it ([#295](https://github.com/marlon-sousa/snapfit-rs/issues/295)).
* **What is not awaited must be no future:** snapfit cannot see that a function is `async`, so a field that does not say `async = true`, or that says `async = false` itself or through the container's `field_defaults`, and is built by an `async fn`, or by any function that returns a future, is the compiler's own error about that future. Built by its type's `new`, by `build = constructor(<fn>)`, by the container's `field_defaults(leaf_build = constructor(<fn>))` or by a builder whose finish is `async`, singleton or transient, it is rustc's "mismatched types", expected the type, found a future, at the field's type, or, for a builder, at the `finish = ...` value, or at the `builder` word when `finish` is left out; a type written through a macro is reported at its token in the macro's call. rustc 1.97 suggests no `.await` inside the user's type or attribute, which could not be followed, even in a generated function that is async, such as the `new()` of an async container or the getter of a transient that is async because a dependency is: there the generated code checks the value's type inside a closure, whose body is not async ([#284](https://github.com/marlon-sousa/snapfit-rs/issues/284)). A factory method written `async fn` for such a field, fallible or not, is rustc's error that the method has an incompatible type for the factories trait, at the user's method. A field that names its `implementation`, whose `new` is an `async fn`, is rustc's "mismatched types", expected the implementation, found a future, at the `implementation` value, whether the field is a trait object or statically dispatched ([#283](https://github.com/marlon-sousa/snapfit-rs/issues/283)). When such a field is fallible and built any way but a factory, it is snapfit's error that what builds it must return a `Result`, not a future, at its `fallible` word, or at the field's name when the container's `field_defaults` make it fallible, and nothing else, a trait-object field too ([#285](https://github.com/marlon-sousa/snapfit-rs/issues/285)). A transient that other transients list in `deps`, or that a sync getter and an async one both build, is reported once, except as §4.A says. The fix in every case is `async = true` on the field, or `field_defaults(async = true)` on the container.

### The async build: `new().await` and `try_new().await`
* **When:** a container is async when at least one of its singletons is async, as it is fallible when one of its singletons is (§5.D). A transient, async or not, never makes it async, since a singleton receives a transient's provider (§4.E). There is no setting to declare it: `mode`, which declared it until 0.4.0, is gone (§0).
* **The names stay:** an async container builds with `pub async fn new() -> Self`, or, when one of its singletons is fallible, `pub async fn try_new() -> Result<Self, snapfit::BuildError>`. Rust's convention keeps an async function's plain name, and a caller that forgets `.await` meets rustc's own error, which suggests adding it. Making one singleton async turns `AppContainer::new()` into `AppContainer::new().await`, and every caller is told.
* **No `Default`:** `Default::default()` cannot be awaited, so an async container implements no `Default`, and neither `Container` nor `FallibleContainer`.
* **The traits:** an async container implements `snapfit::AsyncContainer`, whose `async fn new() -> Self` calls its own, or, when it can fail, `snapfit::AsyncFallibleContainer`, whose `async fn try_new() -> Result<Self, BuildError>` does. They mirror `Container` and `FallibleContainer`, with Rust's own `async fn` in a trait.
* **`Send` is not promised:** the future of `AppContainer::new()` is `Send` when every singleton's build is and every singleton is `Send`, since each one built is held while the next is awaited; under `concurrent_build = true`, every singleton another singleton needs, itself or through a transient's provider, must also be `Sync`, since the builds that need it share it; rustc checks this wherever the code names the container, such as a `spawn` of it. The traits make no such promise, so that every async container implements its trait whatever its fields hold; code generic over them cannot ask for `Send` until Rust stabilises a way to, such as `C: AsyncContainer<new(..): Send>`, which is still experimental. A later version may add, without breaking anyone, a setting that asks a container for a second trait whose future is `Send`.
* **Cancelling:** the caller may drop the future of `new()` before it completes, by a timeout or a `select!`, as with any async function; the singletons already built are dropped, and each one being built stops at the `.await` it was waiting on.

### Concurrent builds (`concurrent_build`)
* **Off by default:** singletons are built one after another, in the order of §6, each awaited before the next starts.
* **`#[container(concurrent_build = true)]`** builds the singletons concurrently: each starts as soon as the singletons it needs are built, so that independent ones, such as `db` and `payment` above, overlap while each waits ([#38](https://github.com/marlon-sousa/snapfit-rs/issues/38)). They share the one task that awaits `new()`, so they are concurrent, not run on several threads; spawning threads would need a runtime. The fresh async values an async transient's getter needs are built concurrently under the same setting (§4.E).
* **The first failure ends the build, and no running build is interrupted:** after the first failure no new build starts; the builds already running finish, every value built is dropped whole, and `try_new()` returns the first failure, one `BuildError`. After a failure, snapfit never drops a build's future in the middle, so every build either completes or never starts. A failed boot therefore takes as long as the slowest build already running.
* **A panic reaches the caller:** a panic in what builds a singleton reaches the caller of `new()` or `try_new()` with its own message, as it does in a sequential build; the builds still running are then dropped.
* **Timing only:** the setting changes when singletons are built, and which failure is noticed first, never what the container holds or the types of what it returns, though a concurrent build's future is `Send` only when the singletons it shares are also `Sync` (above).
* **Refused where it does nothing:** `concurrent_build = true` on a container with no async field, singleton or transient, is refused at the setting, stating that it has nothing to build concurrently. `concurrent_build = false`, the default, is accepted on every container. Its value is `true` or `false`, as `fallible` takes.

### Generated Initialization:
```rust
impl AppContainer {
    /// Builds `AppContainer` with each of its singletons, in the order their dependencies need, awaiting those built asynchronously.
    pub async fn new() -> Self {
        let config = Arc::new(Config::new());
        let db = Arc::new(Database::connect(config.clone()).await);
        let payment = Arc::new(PaymentGateway::start(config.clone()).await);
        let user_service = Arc::new(UserService::new(db.clone()));
        Self { config, db, payment, user_service }
    }

    // Synchronous, zero-cost getters:
    pub fn get_config(&self) -> Arc<Config> { self.config.clone() }
    pub fn get_db(&self) -> Arc<Database> { self.db.clone() }
    pub fn get_payment(&self) -> Arc<PaymentGateway> { self.payment.clone() }
    pub fn get_user_service(&self) -> Arc<UserService> { self.user_service.clone() }
}

impl snapfit::AsyncContainer for AppContainer {
    async fn new() -> Self { Self::new().await }
}
```

---

## 9. Testing Overrides via Generated Builders (planned)

> Not implemented yet: the macro generates no `builder()` and no `with_*()` (see [§0](#0-what-ships-in-each-version)).

A sketch written before 0.5.0: the name of the builder's finish, here `init()`, is still to be decided, on [#42](https://github.com/marlon-sousa/snapfit-rs/issues/42).

No `build.rs` or runtime configuration files are required for testing. The macro generates a fluent builder that allows overriding any node in the dependency graph:

```rust
#[tokio::test]
async fn test_controller_with_mock_db() {
    let mock_db = Arc::new(AppContainerDb::MockDb(MockDb::new()));

    // Override the DB in the DAG before startup:
    let container = AppContainer::builder()
        .with_db(mock_db)
        .init()
        .await
        .unwrap();

    // Controller receives the mock database automatically:
    let controller = container.get_controller();
    assert_eq!(controller.handle().await, "mocked_response");
}
```

---

## 10. Request-Scoped Child Containers (planned)

> Not implemented yet: `parent = ...` on the container and `parent(dep)` in `deps` are compile errors (see [§0](#0-what-ships-in-each-version)).

Child containers allow request-scoped dependencies (e.g. `UserSession`, `RequestId`) to borrow application singletons without re-creating them. A provider (§4.B) that a parent's singleton holds never holds a request-scoped value, since nothing built once captures what lives shorter than it; the rest of their interplay is designed with child containers ([#43](https://github.com/marlon-sousa/snapfit-rs/issues/43)):

```rust
#[container(parent = AppContainer)]
pub struct RequestContainer<'a> {
    // Provided by HTTP request context
    #[singleton]
    session: Arc<UserSession>,

    // Combines parent's singleton DB with request-scoped session
    #[singleton(deps = [parent(db), session])]
    audit_logger: Arc<AuditLogger>,
}
```

### Usage in Web Handlers (e.g., Axum):
```rust
async fn handle_request(
    State(app): State<Arc<AppContainer>>,
    session: UserSession,
) -> impl IntoResponse {
    let req_container = app.create_scope(|builder| {
        builder.with_session(Arc::new(session))
    });

    let logger = req_container.get_audit_logger();
    logger.log("Action performed");
}
```

---

## 11. Crate Layout

How the crates and the macro's code are organised, and the rules the code follows, are in [ARCHITECTURE.md](ARCHITECTURE.md).

---

## 12. Container Introspection (planned)

> Not implemented yet: `introspection = true` is a compile error and the descriptor types were removed from the runtime crate (see [§0](#0-what-ships-in-each-version)).

Users can request a description of the container's graph in the container settings:

```rust
#[container(introspection = true)]
pub struct AppContainer {
    #[singleton]
    config: Arc<Config>,
    #[singleton(deps = [config])]
    db: Arc<Database>,
    #[transient(deps = [config, db])]
    controller: UserController,
}
```

When `introspection = true`, the code generator emits:

```rust
impl AppContainer {
    /// Returns the complete compile-time graph descriptor
    pub fn dependency_graph() -> snapfit::introspection::GraphDescriptor {
        snapfit::introspection::GraphDescriptor {
            nodes: vec![
                snapfit::introspection::NodeDescriptor { name: "config".into(), lifecycle: "singleton".into() },
                snapfit::introspection::NodeDescriptor { name: "db".into(), lifecycle: "singleton".into() },
                snapfit::introspection::NodeDescriptor { name: "controller".into(), lifecycle: "transient".into() },
            ],
            edges: vec![
                snapfit::introspection::EdgeDescriptor { from: "db".into(), to: "config".into() },
                snapfit::introspection::EdgeDescriptor { from: "controller".into(), to: "config".into() },
                snapfit::introspection::EdgeDescriptor { from: "controller".into(), to: "db".into() },
            ],
        }
    }
}
```
