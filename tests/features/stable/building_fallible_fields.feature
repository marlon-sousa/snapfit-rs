Feature: Building a container whose fields can fail

  As a Rust developer whose services read files, open connections or check their settings when they start
  I want to mark the fields whose constructor, builder or factory returns a Result as fallible
  So that the container hands me the first failure, naming the field it came from, instead of panicking

  @v0_2_0
  Scenario: A container whose fallible fields all succeed is built by try_new
    When the shop whose configuration, tax rates, database and payment gateway can each fail is opened and none fails
    Then every field should be built from the value its constructor, builder or factory returned
    And its receipt printer should be built by Default, and its tax rates, a fallible leaf with a build of its own, by their own new

  @v0_2_0
  Scenario: A leaf_build written constructor(new) builds a fallible leaf by its own new, as leaving leaf_build out would
    When the till whose leaf_build is written constructor(new) and whose ledger can fail is opened
    Then its ledger should be built by the ledger's own new

  @v0_2_0 @regression
  Scenario Outline: A fallible field of a container that a macro_rules! writes from tokens is built
    When the tills that a macro_rules! writes from the tokens it is passed are opened
    Then the till passed "<form>" should have built its ledger by the ledger's own new

    Examples:
      | form              |
      | the whole struct  |
      | the fallible word |

  @v0_2_0
  Scenario: The first field that fails stops the build and is named in the error
    When the storefront whose database fails to connect after its configuration is built is opened
    Then the error should say that snapfit could not build the field db of Storefront
    And its source should be the database's own error, saying that port 5432 is taken
    And the configuration should have been built and dropped, and the order service never built

  @v0_2_0
  Scenario Outline: A fallible field written in a way snapfit cannot follow is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture
    And the compiler should report <errors> errors

    Examples:
      | fixture              | line | errors | expected_error                                                                                                                                                                                                                                                                                  |
      | bare_fallible        | 9    | 1      | field 'config': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out                                                                                                                                                             |
      | not_a_fallible_value | 9    | 1      | field 'config': fallible takes true or false, not "yes"; write fallible = true, or fallible = false                                                                                                                                                                                             |
      | fallible_default     | 9    | 1      | field 'rates' is fallible, and build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result                       |
      | fallible_leaf_build  | 14   | 1      | field 'config' is fallible, and the container's leaf_build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result |

  @v0_2_0 @regression
  Scenario: A bad fallible is reported beside a setting the attribute does not know
    Given an invalid container fixture "unreadable_fallible_setting"
    When the fixture is compiled
    Then compilation should fail with "field 'config': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`"
    And compilation should fail with "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the compiler should report 2 errors
    And the error should point at line 9 of the fixture

  @v0_2_0
  Scenario: A fallible field whose constructor returns a plain value is a compile error at its fallible setting
    Given an invalid container fixture "fallible_plain_value"
    When the fixture is compiled
    Then compilation should fail with "the field is fallible, so what builds it must return a `Result`, not `Config`"
    And the error should point at line 14 of the fixture
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario Outline: A fallible trait-object field whose implementation returns no Result is one error, at its fallible setting
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `<built>`"
    And every error should point at line <line> of the fixture
    And the compiler output should not mention "cannot be known at compilation time"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                    | line | built                                             |
      | fallible_implementation_not_a_result                       | 18   | RemoteVault                                       |
      | fallible_implementation_transient_not_a_result             | 18   | RemoteVault                                       |
      | fallible_implementation_of_an_async_container_not_a_result | 26   | RemoteVault                                       |
      | async_fallible_new_building_an_implementation_not_async    | 18   | impl Future<Output = Result<RemoteVault, String>> |

  @v0_5_0
  Scenario Outline: A field that names its implementation, built by a call that returns a Result or an Option the field does not take is one error at its implementation value, or at a builder's finish value or builder word, with no edit after the container's attribute
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should not mention "REASON"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                                | line |
      | infallible_implementation_returning_a_result                                                           | 13   |
      | infallible_implementation_of_an_async_container_returning_a_result                                     | 17   |
      | infallible_implementation_returning_an_option                                                          | 13   |
      | infallible_implementation_of_an_async_container_returning_an_option                                    | 17   |
      | infallible_implementation_built_by_a_constructor_returning_a_result                                    | 13   |
      | infallible_implementation_built_by_a_builder_returning_a_result                                        | 15   |
      | infallible_implementation_transient_of_an_async_getter_returning_a_result                              | 19   |
      | infallible_dispatched_implementation_returning_a_result                                                | 15   |
      | infallible_implementation_of_a_concurrent_container_returning_a_result                                 | 17   |
      | infallible_implementation_through_a_macro_returning_a_result                                           | 21   |
      | infallible_implementation_of_an_async_container_through_a_macro_returning_a_result                     | 25   |
      | infallible_implementation_built_by_leaf_build_returning_a_result                                       | 10   |
      | infallible_implementation_built_by_a_default_finish_returning_a_result                                 | 12   |
      | infallible_implementation_of_an_async_container_built_by_a_builder_through_a_macro_returning_an_option | 23   |
      | fallible_implementation_returning_a_result_of_an_option                                                | 10   |
      | infallible_implementation_transient_through_a_type_macro_returning_a_result                            | 16   |
      | infallible_implementation_transient_of_an_impl_trait_returning_a_result                                | 14   |
      | infallible_dispatched_implementation_transient_returning_a_result                                      | 19   |
      | infallible_implementation_transient_of_a_diamond_returning_a_result                                    | 19   |
      | async_implementation_returning_a_result                                                                | 11   |
      | async_implementation_transient_returning_an_option_received_twice                                      | 15   |
      | async_implementation_transient_returning_a_result_received_by_sync_and_async                           | 15   |
      | async_implementation_builder_with_a_finish_returning_a_result                                          | 16   |
      | macro_written_async_implementation_transient_returning_a_result                                        | 20   |
      | async_concurrent_implementation_joined_returning_a_result                                              | 15   |
      | async_context_implementation_impl_future_returning_a_result                                            | 15   |

  @v0_5_0
  Scenario: Each field that names its implementation, built by a call that returns a Result or an Option it does not take, is its own error, with no edit after the container's attribute
    Given an invalid container fixture "infallible_implementations_returning_results"
    When the fixture is compiled
    Then the error at line 23 of the fixture should say "mismatched types"
    And the error at line 25 of the fixture should say "mismatched types"
    And the error at line 27 of the fixture should say "mismatched types"
    And the error at line 29 of the fixture should say "mismatched types"
    And the compiler output should not mention "REASON"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 4 errors

  @v0_5_0
  Scenario Outline: A transient built in a sync getter and in an async one by a call that builds another type is one error, at its type
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "mismatched types"
    And every error should point at line 14 of the fixture
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                          |
      | transient_not_async_built_in_a_sync_and_an_async_getter          |
      | transient_returning_a_result_built_in_a_sync_and_an_async_getter |

  @v0_2_0
  Scenario: A container with a fallible field has no new, which could not report its error
    Given an invalid container fixture "fallible_container_new"
    When the fixture is compiled
    Then compilation should fail with "named `new` found for struct `Shop`"
    And the error should point at line 19 of the fixture
    And the compiler should report 1 errors

  @v0_2_0
  Scenario: A fallible field whose error does not convert into a boxed error is a compile error at its fallible setting
    Given an invalid container fixture "fallible_error_not_an_error"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `(): std::error::Error` is not satisfied"
    And the error should point at line 14 of the fixture
    And the compiler should report 1 errors

  @v0_2_0
  Scenario: A fallible field whose Result holds another type than the field is a type mismatch, without a question mark the user never wrote
    Given an invalid container fixture "fallible_wrong_value"
    When the fixture is compiled
    Then compilation should fail with "mismatched types"
    And the error should point at line 16 of the fixture
    And the compiler should report 1 errors
    And the compiler output should not mention "`?` operator"
