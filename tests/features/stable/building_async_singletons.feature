Feature: Building async singletons

  As a Rust developer whose services connect asynchronously
  I want a singleton that says async = true to be awaited once, when the container is built
  So that its getter stays synchronous and every service built from it gets the connected value

  @v0_5_0
  Scenario: An async container awaits its async singleton once, and builds what needs it, which says async = false, at once after it
    When the async shop, whose gateway connects asynchronously, is built
    Then the order service should use the connected gateway
    And the gateway getter should return the same singleton every time

  @v0_5_0
  Scenario: A transient of an async container is built fresh on every get from its async singleton
    When the async shop, whose gateway connects asynchronously, is built
    Then every payment should be a new one, made through the connected gateway

  @v0_5_0
  Scenario: The future of new can be awaited on another thread when every singleton and its build are Send
    When the future of the async shop's new is moved to another thread and awaited there
    Then the order service should use the connected gateway

  @v0_5_0
  Scenario: Every way of building an async singleton is awaited
    When the async office is built
    Then its clock should be built by its awaited new, its vault and its mailer by their awaited implementations, and its journal at once

  @v0_5_0
  Scenario: An async container with a fallible singleton is built by try_new
    When the async kiosk, whose terminal connects, is built by try_new
    Then its terminal should be connected to "till 1"

  @v0_5_0
  Scenario: An async container returns the error of a fallible field from try_new, naming it
    When the async kiosk, whose terminal fails to connect, is built by try_new
    Then try_new should return a BuildError naming the field "terminal" of "OfflineKioskContainer", whose source says "the terminal is offline"

  @v0_5_0
  Scenario: A caller that forgets to await new meets rustc's own error at the call
    Given an invalid container fixture "async_new_not_awaited"
    When the fixture is compiled
    Then compilation should fail with "mismatched types"
    And the error should point at line 19 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: An async container has no Default and no Container, which could not await its singletons
    Given an invalid container fixture "async_container_default"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `Shop: Default` is not satisfied"
    And compilation should fail with "the trait bound `Shop: Container` is not satisfied"
    And the error should point at line 19 of the fixture
    And the error should point at line 23 of the fixture
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: What builds an async field and is no future is rustc's own error, at the field's async
    Given an invalid container fixture "async_build_not_a_future"
    When the fixture is compiled
    Then the error at line 22 of the fixture should say "`Database` is not a future"
    And the error at line 24 of the fixture should say "`Clock` is not a future"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: An async fn building a field that does not say async = true is rustc's own error at each such field's type
    Given an invalid container fixture "async_fn_building_a_field_not_async"
    When the fixture is compiled
    Then the error at line 23 of the fixture should say "mismatched types"
    And the error at line 25 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Clock`, found future"
    And the compiler output should mention "expected `Database`, found future"
    And the compiler should report 2 errors

  @v0_1_0
  Scenario: An async field cannot be built by Default
    Given an invalid container fixture "async_default"
    When the fixture is compiled
    Then compilation should fail with "field 'db' is async, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error should point at line 9 of the fixture
