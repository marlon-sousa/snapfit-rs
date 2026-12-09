Feature: Building async singletons

  As a Rust developer whose services connect asynchronously
  I want a singleton that says async = true to be awaited once, when the container is built
  So that its getter stays synchronous and every service built from it gets the connected value

  @v0_5_0
  Scenario: An async container awaits its async singleton once, and builds what needs it after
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

  @v0_1_0
  Scenario: An async field cannot be built by Default
    Given an invalid container fixture "async_default"
    When the fixture is compiled
    Then compilation should fail with "async dependency 'db' cannot be built with build = default, because Default::default() cannot be awaited; remove async, or build it with build = constructor and the name of an async function in brackets"
    And the error should point at line 9 of the fixture

  @v0_1_0 @regression
  Scenario: A transient feeds a transient its value and a singleton its provider, and factories can make trait objects
    Given a container where a transient price list feeds a transient quote and a singleton catalog
    When the container is instantiated
    Then every quote should get its own fresh price list
    And the catalog, built once, should make a fresh price list through its provider every time
    And the trait-object notifier made by its factory should send through "email:northwind"
