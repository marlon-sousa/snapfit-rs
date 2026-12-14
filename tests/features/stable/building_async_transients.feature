Feature: Async transients are awaited on every get, without making the container async

  As a Rust developer whose short-lived values must wait while they are built
  I want an async getter for each such transient, and an async provider
  So that every value stays fresh, while the container itself is still built at once

  @v0_5_0
  Scenario: An async transient is awaited and built afresh on every get, in a container built at once
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then two awaited sessions should be different sessions holding the container's vault

  @v0_5_0
  Scenario: A transient built at once from an async transient has an async getter and an async provider
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then an awaited transcript and one from its awaited provider should hold different sessions holding the container's vault

  @v0_5_0
  Scenario: A sync singleton holding an async transient's provider awaits it in its own method
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then the terminal, built once, should open a new session holding the container's vault on every awaited open

  @v0_5_0
  Scenario: A clone of an async provider moved into a task on another thread makes values there
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then a clone of the session provider awaited in a task on another thread should make a new session there, and the provider kept here another, both holding the container's vault

  @v0_5_0
  Scenario: An async getter borrows the context it is given until its value is built
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then the awaited connection for the server "north" should be logged in to "north"

  @v0_5_0
  Scenario: An async transient that can fail is issued while nothing fails
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then the awaited try_get of the ticket and its provider's get should each issue a new ticket

  @v0_5_0
  Scenario: An async transient that can fail returns its typed error from an awaited try_get
    When the harbour, whose transient session is built by an async new, is opened with new()
    Then once the vault is locked, the awaited try_get of the ticket and its provider's get should each fail with the Ticket variant holding Refused

  @v0_5_0
  Scenario: A library that warns on missing docs and on futures that are not Send gets no warning for an async getter or provider
    Given a container fixture "async_transient_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario: Under field_defaults(async = true), a transient's getter is async, unless it says async = false and receives no async transient as a fresh value
    When the dock, whose field_defaults say async = true, is opened with new()
    Then its berth, async by the default, and its log, which says async = false but receives a fresh berth, should be awaited through their getters and providers, and its note, which says async = false, built at once, each berth holding the container's quay

  @v0_5_0
  Scenario: An async transient cannot be built by Default, which is reported at each field beside its other problems
    Given an invalid container fixture "async_transient_built_by_default"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "field 'session' is async, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error at line 13 of the fixture should say "field 'ticket' is async, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error at line 13 of the fixture should say "field 'ticket' is fallible, and build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario Outline: An async field built by a call whose future returns a Result or an Option the field does not take is one error at the field, with no edit after the container's attribute or inside the user's type
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should mention "<label>"
    And the compiler output should not mention "REASON"
    And the compiler output should not mention "`?` operator"
    And the compiler output should not mention ".await"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                 | line | label                                  |
      | async_singleton_returning_a_result                      | 12   | expected `Clock`, found `Result<Clock, |
      | async_transient_returning_a_result                      | 11   | expected `Clock`, found `Result<Clock, |
      | async_transient_built_concurrently_returning_a_result   | 13   | expected `Clock`, found `Result<Clock, |
      | async_fallible_singleton_returning_a_result_of_a_result | 12   | expected `Clock`, found `Result<Clock, |
      | async_fallible_transient_returning_a_result_of_a_result | 11   | expected `Clock`, found `Result<Clock, |

  @v0_5_0
  Scenario: A fresh value of another type than an async transient's function takes is rustc's error at the dependency's type, not at the container's attribute
    Given an invalid container fixture "async_transients_receiving_a_fresh_value_of_another_type"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "mismatched types"
    And the error at line 19 of the fixture should say "mismatched types"
    And the error at line 27 of the fixture should say "mismatched types"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario Outline: An async transient whose function is no future is one error at its async, however many places build it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<message>"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                   | line | message                                  |
      | async_transient_not_a_future_depended_on                  | 10   | `Session` is not a future                |
      | async_by_default_transient_not_a_future_depended_on       | 12   | `Session` is not a future                |
      | async_transient_sync_builder_depended_on                  | 13   | `Session` is not a future                |
      | async_transient_implementation_not_a_future_depended_on   | 14   | `Local` is not a future                  |
      | async_fallible_transient_not_a_future_depended_on         | 11   | `Result<Session, String>` is not a future |
      | async_transient_not_a_future_through_a_macro              | 14   | `Session` is not a future                |
      | async_transient_not_a_future_held_by_a_singleton          | 10   | `Session` is not a future                |

  @v0_5_0
  Scenario: Two async transients whose functions are no futures are one error each, however many places build them
    Given an invalid container fixture "two_async_transients_not_futures_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "`Session` is not a future"
    And the error at line 15 of the fixture should say "`Clock` is not a future"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A builder whose setters and async finish borrow it builds async singletons and transients, fallible, concurrent or async by default
    Given a container fixture "async_builder_borrowing_its_builder" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning
