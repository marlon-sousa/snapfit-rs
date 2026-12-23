Feature: Providers make a transient's values wherever the container is not at hand

  As a Rust developer whose singleton needs a new short-lived value on every use
  I want a provider of that transient instead of one value built at boot
  So that the transient stays fresh, and can be made on any thread, without the container

  @v0_4_0
  Scenario: A singleton that lists a transient makes fresh values through its provider
    When the shop whose checkout, declared first, lists the transient cart is opened
    Then every cart the checkout starts should be a new cart holding the container's shop config
    And the checkout should stay one singleton

  @v0_4_0
  Scenario: The container hands out the provider of each transient
    When the shop whose checkout, declared first, lists the transient cart is opened
    Then the cart provider the container hands out should make a new cart on every get, holding the container's shop config

  @v0_4_0
  Scenario: A provider cloned into another thread makes values there
    When the shop whose checkout, declared first, lists the transient cart is opened
    Then a clone of the cart provider moved into another thread should make a new cart there, and the provider kept here another, both holding the container's shop config

  @v0_4_0
  Scenario: A provider shows only its name when debugged, so a service holding one can derive Debug
    When the shop whose checkout, declared first, lists the transient cart is opened
    Then the cart provider's Debug output should be "ShopCartProvider { .. }"
    And the checkout's Debug output should be "Checkout { carts: ShopCartProvider { .. } }"

  @v0_4_0
  Scenario: A factory and a builder of a singleton receive the provider of a transient it lists
    When the counters whose till is built by a factory and whose kiosk by a builder are opened
    Then the till's provider, from the factory's inputs, should make a new cart on every get
    And the kiosk's provider, from its builder's setter, should make a new cart on every get

  @v0_4_0
  Scenario: The provider of a transient that can fail returns what its getter returns
    When the box office's counter, holding the provider of a ticket that can fail, sells a ticket, then sells again once the show is sold out
    Then the first sale should succeed, and the second should return a BuildError naming the ticket of BoxOffice, whose source says "the show is sold out"

  @v0_4_0
  Scenario: A fallible singleton that asks a provider for a value while the container is built lets try_new open the container when the value is made
    When the opening night, whose door check issues one ticket through the ticket's provider while the container is built, is opened
    Then try_new should open the theatre

  @v0_4_0
  Scenario: A fallible singleton that asks a provider for a value while the container is built makes try_new fail when the value fails
    When the sold-out night, whose door check issues one ticket through the ticket's provider while the container is built, is opened
    Then try_new should return a BuildError naming the door_check of SoldOutNight, whose source is the BuildError naming its ticket, whose source says "the show is sold out"

  @v0_4_0 @regression
  Scenario: A transient named like a provider getter is accepted when its getter can fail, itself or through its chain
    When the box office's fields named like the provider getters of the ticket and the pass, and those providers, are each asked for a value while tickets remain
    Then every one of them should give its value, the fields named like provider getters through try_get

  @v0_4_0
  Scenario: A singleton that lists transients taking a context gives that context to their providers
    When the front desk, whose greeting, room key and check-in take the guest being served, is opened
    Then the concierge, built once, should welcome the guest "Ada" with the greeting "Welcome, Ada" and the key of room 101

  @v0_4_0
  Scenario: A transient with no context receives the provider of a transient that takes one
    When the front desk, whose greeting, room key and check-in take the guest being served, is opened
    Then the bellhop, whose getter takes no guest, should greet the guest "Ada" with "Welcome, Ada"

  @v0_4_0
  Scenario: A transient whose context is the same type under another name receives the provider
    When the front desk, whose greeting, room key and check-in take the guest being served, is opened
    Then the usher, given the visitor "Bo", should greet that visitor with "Welcome, Bo" through the greeting's provider

  @v0_4_0
  Scenario: The provider of a transient that takes a context is given that context on every get
    When the front desk, whose greeting, room key and check-in take the guest being served, is opened
    Then the greeting provider the container hands out should greet the guest "Ada" with "Welcome, Ada" on every get
    And a clone of the greeting provider moved into another thread should greet the guest "Bo" there with "Welcome, Bo"

  @v0_4_0
  Scenario: A transient's factory reaches a transient whose context it holds through that transient's provider
    When the front desk, whose greeting, room key and check-in take the guest being served, is opened
    Then the confirmation's factory, given a booking of 3 nights for the guest "Ada", should greet that guest through the greeting's provider: "Welcome, Ada, for 3 nights"

  @v0_4_0
  Scenario: A transient holding the provider of one that can fail cannot fail itself, and the provider's get returns the error
    When the front desk, whose greeting, room key and check-in take the guest being served, is opened
    Then the bellhop should check in the guest "Ada", and a guest with no name should get a BuildError naming the check_in of FrontDesk, whose source says "the guest gave no name"

  @v0_4_0 @regression
  Scenario: A field named like a provider getter is refused when it receives the provider of a transient that can fail
    Given an invalid container fixture "provider_getter_taken_behind_provider"
    When the fixture is compiled
    Then compilation should fail with "field 'check_in_provider' would have the getter get_check_in_provider, which the transient 'check_in' already has for its provider; rename one of the two fields"
    And the error should point at line 12 of the fixture
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: A field whose getter would be a transient's provider getter is refused at that field
    Given an invalid container fixture "provider_getter_taken"
    When the fixture is compiled
    Then compilation should fail with "field 'cart_provider' would have the getter get_cart_provider, which the transient 'cart' already has for its provider; rename one of the two fields"
    And the error should point at line 12 of the fixture
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: A singleton whose provider leads back to itself is a cycle
    Given an invalid container fixture "provider_cycle"
    When the fixture is compiled
    Then compilation should fail with "dependency cycle: checkout depends on cart, which depends on checkout"
    And the error should point at line 9 of the fixture
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: Every field whose getter is a transient's provider getter is refused with the container's other problems
    Given an invalid container fixture "several_provider_problems"
    When the fixture is compiled
    Then compilation should fail with "field 'cart_provider' would have the getter get_cart_provider, which the transient 'cart' already has for its provider; rename one of the two fields"
    And the error should point at line 13 of the fixture
    And compilation should fail with "field 'bag_provider' would have the getter get_bag_provider, which the transient 'bag' already has for its provider; rename one of the two fields"
    And the error should point at line 19 of the fixture
    And compilation should fail with "unknown dependency 'drawer' on field 'till'"
    And the error should point at line 22 of the fixture
    And the compiler should report 3 errors

  @v0_4_0 @regression
  Scenario: A provider nobody asks for a value warns about nothing
    Given a container fixture "unused_provider" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0 @regression
  Scenario: A container nobody uses, whatever its fields, warns about nothing
    Given a container fixture "unused_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario: A provider nobody asks for, of a container written through a macro, warns about nothing
    Given a container fixture "provider_never_asked_for" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0 @regression
  Scenario: A provider holding singletons with a raw name, the name clone, or a name from a macro is cloned
    Given a container fixture "provider_holding_awkward_names" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning
