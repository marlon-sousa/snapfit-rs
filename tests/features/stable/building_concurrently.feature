Feature: Building an async container's singletons concurrently

  As a Rust developer whose services connect to several slow systems when they start
  I want to say that my container builds its async singletons concurrently
  So that independent connections overlap while each waits, instead of adding up

  @v0_5_0
  Scenario: Building concurrently a container that has nothing async is refused at the setting
    Given an invalid container fixture "concurrent_build_with_nothing_async"
    When the fixture is compiled
    Then compilation should fail with "concurrent_build = true has nothing to build concurrently, because no field of 'App' is async"
    And the error should point at line 9 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: A concurrent_build that is not true or false is refused at the setting
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<message>"
    And the error should point at line 8 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                         | message                                                                                                                    |
      | concurrent_build_bare           | the setting 'concurrent_build' needs a value, such as concurrent_build = true                                              |
      | concurrent_build_in_parentheses | concurrent_build takes its value after '=', not in parentheses; write concurrent_build = true, or concurrent_build = false |
      | concurrent_build_quoted         | concurrent_build takes true or false, not "true"; write concurrent_build = true, or concurrent_build = false               |

  @v0_5_0
  Scenario: Singletons that need nothing of each other overlap while each waits
    When the shop whose database and payments each wait on the network is built concurrently
    Then the payments should start before the database finishes, and the checkout only once both finish

  @v0_5_0
  Scenario: Singletons that are async only through field_defaults are built concurrently
    When the shop whose database and payments are async only through its field_defaults is built concurrently
    Then the payments should start before the database finishes, and the checkout only once both finish

  @v0_5_0
  Scenario: A container whose only async field is a transient accepts concurrent_build = true
    When the kiosk, whose only async field is a transient and which says concurrent_build = true, is built by its synchronous new and asked for its database
    Then the database should be connected when its getter is awaited

  @v0_5_0
  Scenario: A singleton starts as soon as the singletons it needs are built, without waiting for the others
    When the desk whose notifier needs only its quick inbox, beside a slow archive, is built
    Then the notifier should start as soon as the inbox finishes, while the archive is still opening

  @v0_5_0
  Scenario: A deep container compiles and builds in a task, however many singletons need one another
    When the warehouse, 30 pallets that each rest on the one below, is built by a task
    Then its top pallet should be 30 pallets high

  @v0_5_0
  Scenario: A singleton held by value is cloned only for the singletons that need it
    When the kiosks, whose two tills each need its price list, are built concurrently
    Then the price list should have been cloned twice, once for each till

  @v0_5_0
  Scenario: The future of new does not hold the shared builds, which would grow the caller's stack
    When the library, whose two catalogues each load a large page, starts to be built
    Then the future of its new should be smaller than one page

  @v0_5_0
  Scenario: A running build finishes whole when the only build that needs it has given up
    When the cafe whose grinder fails while its boiler is still heating is built
    Then try_new should return the grinder's failure
    And the boiler should finish heating and be dropped, and the barista should never start

  @v0_5_0
  Scenario: A panic in what builds a singleton reaches the caller, and the running builds are dropped
    When the cafe whose grinder panics while its boiler is still heating is built
    Then the caller of new should meet the grinder's own panic
    And the boiler should stop heating, and the barista should never start

  @v0_5_0
  Scenario: Dropping the future of new stops the running builds and starts no other
    When the future of new is dropped while the boiler of a cafe is still heating
    Then the boiler should stop heating, and the barista should never start

  @v0_5_0
  Scenario: A container with nothing async accepts concurrent_build = false
    When the counter, which has nothing async and says concurrent_build = false, is built
    Then it should be built by its synchronous new, holding its settings

  @v0_5_0
  Scenario: With concurrent_build = false, singletons are built one after another
    When the shop whose database and payments each wait on the network is built one after another
    Then the database should finish before the payments start, and the checkout come last

  @v0_5_0
  Scenario: The first failure lets the running builds finish and starts no other
    When the office whose cache fails while its ledger is still opening is built
    Then try_new should return the cache's failure, naming the field cache of Office
    And the ledger should finish opening, and the report, which needs it, should never start

  @v0_5_0
  Scenario: A transient's getter builds the fresh values it needs concurrently
    When an offer is asked of the market, which builds fresh values concurrently
    Then the stock should start before the quote finishes, and the offer only once both finish

  @v0_5_0
  Scenario: A transient's provider builds the fresh values it needs concurrently
    When an offer is asked of the market's offer provider, under concurrent_build = true
    Then the stock should start before the quote finishes, and the offer only once both finish

  @v0_5_0
  Scenario: With concurrent_build = false, a transient's fresh values are built one after another
    When an offer is asked of the market, which builds fresh values one after another
    Then the quote should finish before the stock starts, and the offer come last

  @v0_5_0
  Scenario: The first failure of a transient's fresh values lets the running ones finish and starts no other
    When a booking is asked of the agency, whose rate fails while its ledger is still opening
    Then try_get_booking should return the rate's failure, naming the field rate of Agency
    And the ledger should finish opening, and neither the summary, which needs it, nor the booking should start

  @v0_5_0
  Scenario: A shared singleton that is not Clone is rustc's own error at its field, never one about how builds are shared
    Given an invalid container fixture "concurrent_singleton_not_clone"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `Config: Clone` is not satisfied"
    And every error should point at line 12 of the fixture
    And the compiler output should not mention "Shared"
    And the compiler output should not mention "maybe_done"
    And the compiler output should not mention "#[container"

  @v0_5_0
  Scenario: Only a container built concurrently that shares a singleton that is Send but not Sync, itself or through a provider, is refused where it is spawned
    Given an invalid container fixture "concurrent_shared_singleton_not_sync_spawned"
    When the fixture is compiled
    Then the error at line 111 of the fixture should say "future cannot be sent between threads safely"
    And the error at line 112 of the fixture should say "future cannot be sent between threads safely"
    And the error at line 113 of the fixture should say "future cannot be sent between threads safely"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario Outline: A joined fresh value whose call builds another type is rustc's own error at its field alone
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should not mention "`?` operator"
    And the compiler output should not mention "arguments to this function are incorrect"
    And the compiler should report 1 errors

    Examples:
      | fixture                                    | line |
      | concurrent_fresh_value_wrong_type          | 13   |
      | concurrent_fallible_fresh_value_wrong_type | 13   |

  @v0_5_0
  Scenario: A container written through a macro whose joined fresh value returns another type is one error at its field
    Given an invalid container fixture "macro_written_async_transient_new_returning_another_type_joined"
    When the fixture is compiled
    Then the error at line 21 of the fixture should say "mismatched types"
    And every error should point at line 21 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: What a concurrent build generates gives clippy nothing to report
    Given a container fixture "concurrent_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario Outline: Singletons and transients that can fail build concurrently whatever traits are in scope
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

    Examples:
      | fixture                              |
      | no_implicit_prelude                  |
      | trait_every_type_implements_in_scope |

  @v0_5_0
  Scenario: A joined fresh value whose function returns another type is one error at its field, however many transients receive it
    Given an invalid container fixture "concurrent_transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And every error should point at line 11 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: A fallible joined fresh value whose function returns another type is one error at its field, however many transients receive it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "mismatched types"
    And every error should point at line 14 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                |
      | concurrent_fallible_transient_returning_another_type_depended_on       |
      | concurrent_typed_fallible_transient_returning_another_type_depended_on |

  @v0_5_0
  Scenario: Several mistakes in joined fresh values are one error each, however many transients receive them
    Given an invalid container fixture "several_mistakes_in_async_transients_joined"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And the error at line 15 of the fixture should say "mismatched types"
    And the error at line 17 of the fixture should say "this function takes 3 arguments but 2 arguments were supplied"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A joined fresh value whose function is no future is one error at its async, however many places build it
    Given an invalid container fixture "concurrent_transient_not_a_future_depended_on"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "`Session` is not a future"
    And the compiler should report 1 errors
