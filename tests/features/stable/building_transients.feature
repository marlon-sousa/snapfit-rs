Feature: Building transient fields afresh on every get

  As a Rust developer whose services hold state of their own for one use, such as a cart or a session
  I want to mark those fields #[transient] on the stable build
  So that every get builds a new value from the container's singletons, however the field says it is built

  @v0_4_0
  Scenario: A transient dependency is built fresh on every get and shares its singletons
    When the shop whose transient cart depends on the shop config is opened
    Then two carts should be different instances
    And both carts should reference the shop's config

  @v0_4_0
  Scenario: A transient factory builds a fresh value on every get from the container's singletons
    When the shop whose transient auth session is built by a factory from the shop config is opened
    Then every auth session should be built again by the factory from the shop's config

  @v0_4_0
  Scenario Outline: A transient is made again on every get, however its field says it is built
    When the ticket desks are opened
    Then every <field> ticket should be a new one, made by its <made_by>

    Examples:
      | field   | made_by     |
      | issued  | constructor |
      | printed | builder     |
      | blank   | default     |
      | leaf    | default     |

  @v0_4_0
  Scenario: A transient field is left out of the container's struct
    When the ticket desks are opened
    Then the leaf desk, whose one field is a transient, should take no memory

  @v0_4_0
  Scenario: A transient that depends on a transient gets a new value of it every time
    When the ticket desks are opened
    Then every receipt should hold a new ticket of its own

  @v0_4_0
  Scenario Outline: A transient that names its implementation is a new value of it on every get, dispatched statically or held as a trait object
    When the bank whose transient tellers name their implementations is opened
    Then every <field> teller should be a new <kind>

    Examples:
      | field   | kind    |
      | clerk   | clerk   |
      | machine | machine |
      | dynamic | clerk   |

  @v0_4_0 @regression
  Scenario: An async transient is refused at its field
    Given an invalid container fixture "async_transient"
    When the fixture is compiled
    Then compilation should fail with "transient dependency 'request' cannot be async because getters are synchronous"
    And the error should point at line 17 of the fixture
    And the compiler should report 1 errors

  @v0_1_0 @regression
  Scenario: A transient feeds a transient its value and a singleton its provider, and factories can make trait objects
    Given a container where a transient price list feeds a transient quote and a singleton catalog
    When the container is instantiated
    Then every quote should get its own fresh price list
    And the catalog, built once, should make a fresh price list through its provider every time
    And the trait-object notifier made by its factory should send through "email:northwind"
