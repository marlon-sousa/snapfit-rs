Feature: Building an async field with a factory or a builder

  As a Rust developer whose service is opened over the network through a factory I write or a builder
  I want the container to await my async factory, or my builder's finish, while it builds
  So that an async field is built every way a sync one is, with no crate boxing my futures

  @v0_5_0
  Scenario: An async factory and a sync factory live side by side in one factories trait
    When the kitchen whose pantry is built by an async factory and its menu by a sync one is opened
    Then the chef should cook from the pantry the async factory stocked and the menu the sync factory wrote

  @v0_5_0
  Scenario: A container whose async factory's future can move between threads can be built on another thread
    When the kitchen is built on another thread
    Then the chef should cook from the pantry the async factory stocked and the menu the sync factory wrote

  @v0_5_0
  Scenario: An async factory that can fail makes try_new return its error, naming its field
    When the canteen whose stove's async factory fails is opened
    Then try_new should return a BuildError naming the stove of Canteen, whose source says the stove did not light

  @v0_5_0
  Scenario: A transient built by an async factory is built afresh on every awaited get, while its container stays sync
    When the counter whose ticket is built by an async factory issues two tickets
    Then each ticket should be built afresh by the awaited factory, numbered 1 and 2

  @v0_5_0
  Scenario: An async factory borrows its caller's context across its await, and awaits the provider it receives
    When the switchboard places a call to the north server, whose async factory awaits a line from its provider
    Then the call should reach the north server, read from the borrowed context, on the line's port 443

  @v0_5_0
  Scenario: An async builder's start and setters are called as they are, and its finish alone is awaited
    When the bakery whose oven bon builds and whose delivery a hand-written builder dispatches is opened
    Then the oven should be heated by its awaited bon builder with the container's config
    And the delivery should be dispatched by its awaited finish, from the container's config

  @v0_5_0
  Scenario: A transient built by an async builder that can fail returns its value or its error on every awaited try_get, while its container stays sync
    When the depot whose parcel an async builder ships, unless the scale finds it too heavy, ships two parcels
    Then the first try_get should return the parcel the awaited finish shipped, weighing 5 kg
    And the second try_get should return a BuildError naming the parcel of Depot, whose source says it is too heavy to ship

  @v0_5_0
  Scenario: A public factories trait with an async method gets no warning that it promises no Send
    Given a container fixture "async_factory_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario: A factory of an async field written as a plain fn is the compiler's error at the method
    Given an invalid container fixture "async_factory_written_sync"
    When the fixture is compiled
    Then compilation should fail with "method should be `async` or return a future, but it is synchronous"
    And the error should point at line 13 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: An async factory field whose trait is not implemented is one error at the field, as a sync one is
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `<container>: <container>Factories` is not satisfied"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                             | container   | line |
      | async_factory_not_implemented                                       | Kitchen     | 9    |
      | async_factory_of_a_transient_not_implemented_depended_on            | Shop        | 16   |
      | async_fallible_factory_with_a_context_not_implemented               | Switchboard | 8    |
      | async_factory_not_implemented_through_a_macro                       | Kitchen     | 16   |
      | async_factory_of_a_transient_a_diamond_depends_on_not_implemented   | Shop        | 26   |
      | async_factory_of_an_impl_trait_transient_not_implemented            | Shop        | 8    |
      | async_factory_of_a_type_macro_transient_not_implemented_depended_on | Shop        | 25   |
      | async_factory_of_a_dispatched_singleton_not_implemented             | Shop        | 16   |

  @v0_5_0
  Scenario Outline: Two factory fields whose trait is not implemented are one error at each field, however many places build them
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <first> of the fixture should say "the trait bound `Shop: ShopFactories` is not satisfied"
    And the error at line <second> of the fixture should say "the trait bound `Shop: ShopFactories` is not satisfied"
    And the compiler should report 2 errors

    Examples:
      | fixture                                                   | first | second |
      | async_factories_of_a_deprecated_container_not_implemented | 12    | 14     |
      | sync_factories_of_transients_not_implemented_depended_on  | 18    | 24     |

  @v0_5_0
  Scenario: Several factory fields built concurrently, whose trait is not implemented, are one error at each field
    Given an invalid container fixture "async_factories_not_implemented_built_concurrently"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "the trait bound `Kitchen: KitchenFactories` is not satisfied"
    And the error at line 17 of the fixture should say "the trait bound `Kitchen: KitchenFactories` is not satisfied"
    And the error at line 20 of the fixture should say "the trait bound `Kitchen: KitchenFactories` is not satisfied"
    And the error at line 23 of the fixture should say "the trait bound `Kitchen: KitchenFactories` is not satisfied"
    And the compiler should report 4 errors

  @v0_5_0
  Scenario: An async field whose builder's finish is not async is the compiler's error at its async setting
    Given an invalid container fixture "async_builder_sync_finish"
    When the fixture is compiled
    Then compilation should fail with "`Catalog` is not a future"
    And the error should point at line 34 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: A builder whose start is async is the compiler's error at the first call made on its future
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                          | line | expected_error             |
      | async_builder_start_with_setter  | 33   | no method named `config`   |
      | async_builder_start_with_label   | 33   | no method named `origin`   |
      | async_builder_start_finish_alone | 24   | no method named `build`    |
      | async_builder_start_named_finish | 25   | no method named `dispatch` |
