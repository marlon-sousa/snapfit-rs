Feature: Unstable lifecycles behind the `unstable` feature

  As a Rust developer who opted in to snapfit's unstable APIs
  I want async containers to keep working
  So that I can try them before their API is stabilised

  @unstable
  Scenario: An async container awaits its async singletons once at startup
    Given an async container whose gateway connects asynchronously
    When the async container is initialized
    Then the order service should use the connected gateway
    And the gateway getter should return the same singleton every time

  @unstable
  Scenario: A transient of an async container is built fresh on every get from its async singleton
    Given an async container whose gateway connects asynchronously
    When the async container is initialized
    Then every payment should be a new one, made through the connected gateway

  @unstable @regression
  Scenario: A transient feeds a transient its value and a singleton its provider, and factories can make trait objects
    Given a container where a transient price list feeds a transient quote and a singleton catalog
    When the container is instantiated
    Then every quote should get its own fresh price list
    And the catalog, built once, should make a fresh price list through its provider every time
    And the trait-object notifier made by its factory should send through "email:northwind"

  @unstable
  Scenario: An async transient is refused at its field alone, because its getter is synchronous
    Given an invalid container fixture "async_transient"
    When the fixture is compiled
    Then compilation should fail with "transient dependency 'request' cannot be async because getters are synchronous"
    And the error should point at line 17 of the fixture
    And the compiler should report 1 errors

  @unstable
  Scenario: A container's leaf_build skips its async leaves, which keep their own new
    When the async depot whose leaf_build is default is initialized
    Then its region should be built by Default, and its async warehouse by its own new

  @unstable
  Scenario: An async container returns the error of a fallible field, naming it, from init
    When the async kiosk whose terminal fails to connect is initialized
    Then init should return a BuildError naming the terminal of KioskContainer, whose source says the terminal is offline

  @unstable
  Scenario: An async field cannot be built by Default
    Given an invalid container fixture "async_default"
    When the fixture is compiled
    Then compilation should fail with "async dependency 'db' cannot be built with build = default, because Default::default() cannot be awaited; remove async, or build it with build = constructor and the name of an async function in brackets"
    And the error should point at line 9 of the fixture

  @unstable
  Scenario Outline: Planned container features stay refused with the unstable feature enabled
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error> is planned for a future version of snapfit and is not implemented yet"
    And the error should point at line <line> of the fixture

    Examples:
      | fixture                  | line | expected_error                          |
      | planned_parent_container | 7    | #[container(parent = ...)]              |
      | planned_introspection    | 7    | #[container(introspection = true)]      |
      | generic_container        | 4    | generic parameters on container 'Repo'  |
      | planned_async_factory    | 8    | build = factory on async dependency 'db' |
      | planned_async_builder    | 8    | build = builder on async dependency 'exporter' |
      | planned_fallible_transient | 16 | fallible = true on transient dependency 'request' |

  @unstable @regression
  Scenario: A trait-object field without a factory is told to name its implementation or build it in a factory, as on the stable build
    Given an invalid container fixture "trait_object_without_factory"
    When the fixture is compiled
    Then compilation should fail with "field 'store' has a trait-object type, which has no constructor; name the type the container builds, such as implementation = StripeGateway, or add build = factory to the field and build it in the build_store method of the container's factories trait"
    And the error should point at line 8 of the fixture

  @unstable
  Scenario: A transient trait-object field is built afresh from the implementation it names
    When the desk whose transient reader names its implementation is opened
    Then every get of its reader should build a new trait object, reading from disk
    And its ledger should open a new reader through the reader's provider every time, reading from disk
