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
  Scenario: A container's transients are async by default, unless one says async = false and receives nothing async
    When the dock, whose fields are async by default, is opened with new()
    Then its berth should be awaited, by the default, its note built at once, as it says async = false, and its log awaited, as it receives a fresh berth
