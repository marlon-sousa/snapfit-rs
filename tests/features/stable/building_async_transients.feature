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
