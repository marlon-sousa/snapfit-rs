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
  Scenario: Every other form of an async field naming its implementation is awaited as that implementation, built concurrently on another thread
    When the future of the async bank's try_new, whose vaults name their implementations, is moved to another thread and awaited there
    Then its teller should read the remote vault its builder awaited, the safe vault its fallible new awaited, a cache its transient awaited, and a ledger by its alias and by its name without its lifetime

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
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 2 errors

  # A transient that other transients depend on is reported once, however many depend on it: #287.
  @v0_5_0
  Scenario Outline: Every other way an async fn builds a field that does not say async = true is a compiler error about the future it returns
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<message>"
    And every error should point at line <line> of the fixture
    And the compiler output should mention "<label>"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report <count> errors

    Examples:
      | fixture                                                       | line | message                                                                                                               | label                                                  | count |
      | async_new_building_a_singleton_beside_an_async_transient      | 16   | mismatched types                                                                                                      | expected `Clock`, found future                         | 1     |
      | async_new_building_a_singleton_depended_on                    | 16   | mismatched types                                                                                                      | expected `Clock`, found future                         | 1     |
      | future_returning_fn_building_a_field_not_async                | 13   | mismatched types                                                                                                      | expected `Database`, found future                      | 1     |
      | async_false_on_a_field_built_by_an_async_fn                   | 15   | mismatched types                                                                                                      | expected `Clock`, found future                         | 1     |
      | async_false_by_field_defaults_on_a_field_built_by_an_async_fn | 15   | mismatched types                                                                                                      | expected `Clock`, found future                         | 1     |
      | async_finish_building_a_field_not_async                       | 22   | mismatched types                                                                                                      | expected `Catalog`, found future                       | 1     |
      | async_finish_building_a_transient_not_async                   | 21   | mismatched types                                                                                                      | expected `Receipt`, found future                       | 1     |
      | async_named_finish_building_a_field_not_async                 | 21   | mismatched types                                                                                                      | expected `Catalog`, found future                       | 1     |
      | async_finish_with_deps_building_a_field_not_async             | 32   | mismatched types                                                                                                      | expected `Catalog`, found future                       | 1     |
      | async_factory_building_a_field_not_async                      | 13   | method `build_pantry` has an incompatible type for trait                                                              | expected `Arc<Pantry>`, found future                   | 1     |
      | async_factory_building_a_transient_not_async                  | 12   | method `build_basket` has an incompatible type for trait                                                              | expected `Basket`, found future                        | 1     |
      | async_fallible_factory_building_a_field_not_async             | 14   | method `build_pantry` has an incompatible type for trait                                                              | expected `Result<Arc<Pantry>, Box<...>>`, found future | 1     |
      | async_new_building_a_transient_not_async                      | 14   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_constructor_building_a_transient_not_async              | 14   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_new_building_a_transient_with_a_context                 | 12   | mismatched types                                                                                                      | expected `Report`, found future                        | 1     |
      | async_new_building_a_transient_behind_a_provider              | 16   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_new_building_a_transient_of_an_async_container          | 18   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_new_building_a_transient_depended_on                    | 15   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_new_building_a_transient_two_transients_depend_on       | 11   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_new_building_a_transient_a_chain_depends_on             | 11   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_new_building_a_transient_a_diamond_depends_on           | 11   | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_constructor_building_a_transient_depended_on            | 9    | mismatched types                                                                                                      | expected `Session`, found future                       | 1     |
      | async_finish_building_a_transient_depended_on                 | 10   | mismatched types                                                                                                      | expected `Receipt`, found future                       | 1     |
      | async_leaf_build_building_a_transient_depended_on             | 9    | mismatched types                                                                                                      | expected `Archive`, found future                       | 1     |
      | async_factory_building_a_transient_depended_on                | 13   | method `build_basket` has an incompatible type for trait                                                              | expected `Basket`, found future                        | 1     |
      | async_new_building_an_implementation_transient_depended_on    | 11   | mismatched types                                                                                                      | expected `RemoteVault`, found future                   | 1     |
      | async_fallible_constructor_building_a_transient_depended_on   | 12   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Session, Closed>>`  | this field is fallible                                 | 1     |
      | async_new_building_a_field_not_async_through_a_macro          | 22   | mismatched types                                                                                                      | expected `Database`, found future                      | 1     |
      | async_leaf_build_building_a_field_not_async                   | 15   | mismatched types                                                                                                      | expected `Archive`, found future                       | 1     |
      | async_leaf_build_building_a_transient_not_async               | 11   | mismatched types                                                                                                      | expected `Archive`, found future                       | 1     |
      | async_new_building_an_implementation_not_async                | 18   | mismatched types                                                                                                      | expected `RemoteVault`, found future                   | 1     |
      | async_new_building_an_implementation_transient_not_async      | 18   | mismatched types                                                                                                      | expected `RemoteVault`, found future                   | 1     |
      | async_fallible_constructor_building_a_field_not_async         | 25   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Database, Down>>`   | this field is fallible                                 | 1     |
      | async_constructor_building_a_field_fallible_by_field_defaults | 26   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Database, Down>>`   | this field is fallible                                 | 1     |
      | async_finish_building_a_transient_fallible_by_field_defaults  | 15   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Receipt, String>>`  | this field is fallible                                 | 1     |
      | async_fallible_new_building_a_field_not_async                 | 23   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Database, Down>>`   | this field is fallible                                 | 1     |
      | async_fallible_leaf_build_building_a_field_not_async          | 14   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Archive, String>>`  | this field is fallible                                 | 1     |
      | async_fallible_finish_building_a_field_not_async              | 33   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Catalog, Missing>>` | this field is fallible                                 | 1     |
      | async_fallible_constructor_building_a_transient_not_async     | 24   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Session, Closed>>`  | this field is fallible                                 | 1     |
      | async_fallible_new_building_a_transient_with_a_typed_error    | 17   | the field is fallible, so what builds it must return a `Result`, not `impl Future<Output = Result<Session, Closed>>`  | this field is fallible                                 | 1     |

  @v0_5_0
  Scenario: Two transients of a chain built by async fns that do not say async = true are one error each, however many transients build them
    Given an invalid container fixture "async_new_building_two_transients_of_a_chain"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the error at line 13 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Session`, found future"
    And the compiler output should mention "expected `Cart`, found future"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: An async fn building a transient that does not say async = true, built in a sync getter and in an async one, is one error
    Given an invalid container fixture "async_new_building_a_transient_in_a_sync_and_an_async_getter"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And every error should point at line 11 of the fixture
    And the compiler output should mention "expected `Session`, found future"
    And the compiler output should mention "expected due to this type"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario Outline: An async fn building a field that does not say async = true where the generated code around it is async is the compiler's error at the field, with no .await to add inside the user's type
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<message>"
    And every error should point at line <line> of the fixture
    And the compiler output should mention "<label>"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report <count> errors

    Examples:
      | fixture                                                         | line | message          | label                               | count |
      | async_new_building_a_singleton_of_an_async_container            | 16   | mismatched types | expected `Clock`, found future      | 1     |
      | async_finish_building_a_singleton_of_an_async_container         | 19   | mismatched types | expected `Catalog`, found future    | 1     |
      | async_new_building_a_singleton_built_concurrently               | 16   | mismatched types | expected `Clock`, found future      | 1     |
      | async_false_under_async_field_defaults                          | 16   | mismatched types | expected `Clock`, found future      | 1     |
      | async_new_building_a_transient_async_through_a_dependency       | 17   | mismatched types | expected `Cart`, found future       | 1     |
      | async_new_building_a_dispatched_singleton_of_an_async_container | 28   | mismatched types | expected `SmtpMailer`, found future | 1     |
      | async_constructor_building_a_singleton_of_an_async_container    | 16   | mismatched types | expected `Clock`, found future      | 1     |
      | async_leaf_build_building_a_singleton_of_an_async_container     | 16   | mismatched types | expected `Archive`, found future    | 1     |

  @v0_5_0 @regression
  Scenario Outline: A statically dispatched field whose implementation is built by an async fn, and that does not say async = true, is the compiler's error at its implementation
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should mention "expected `SmtpMailer`, found future"
    And the compiler output should not mention "not one of the implementations"
    And the compiler should report 1 errors

    Examples:
      | fixture                                             | line |
      | async_new_building_a_dispatched_singleton_not_async | 20   |
      | async_new_building_a_dispatched_transient_not_async | 19   |

  @v0_5_0 @regression
  Scenario: Several fields of an async container built by the wrong call are each one error, at their own field, with no .await to add
    Given an invalid container fixture "async_container_with_several_fields_built_by_the_wrong_call"
    When the fixture is compiled
    Then the error at line 49 of the fixture should say "mismatched types"
    And the error at line 51 of the fixture should say "mismatched types"
    And the error at line 53 of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `RemoteVault`"
    And the error at line 56 of the fixture should say "mismatched types"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler output should not mention "cannot be known at compilation time"
    And the compiler output should not mention "not one of the implementations"
    And the compiler should report 4 errors

  @v0_5_0 @regression
  Scenario: Several fields built by the wrong call in a concurrent build and in a getter async through a dependency are each one error, at their own field, with no .await to add
    Given an invalid container fixture "async_concurrent_container_with_several_fields_built_by_the_wrong_call"
    When the fixture is compiled
    Then the error at line 58 of the fixture should say "mismatched types"
    And the error at line 59 of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `RemoteVault`"
    And the error at line 65 of the fixture should say "mismatched types"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler output should not mention "cannot be known at compilation time"
    And the compiler output should not mention "not one of the implementations"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: An async container written by a macro reports each field built by the wrong call once, at the field, with no .await to add
    Given an invalid container fixture "async_container_through_a_macro_building_fields_not_async"
    When the fixture is compiled
    Then the error at line 46 of the fixture should say "mismatched types"
    And the error at line 38 of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `RemoteVault`"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler output should not mention "cannot be known at compilation time"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: A concurrent build written by a macro reports each implementation built by an async fn once, at its token in the macro's call, with no .await to add
    Given an invalid container fixture "async_concurrent_container_through_a_macro_building_implementations_not_async"
    When the fixture is compiled
    Then the error at line 53 of the fixture should say "mismatched types"
    And every error should point at line 53 of the fixture
    And the compiler output should mention "expected `AsyncVault`, found future"
    And the compiler output should mention "expected `SmtpMailer`, found future"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler output should not mention "not one of the implementations"
    And the compiler output should not mention "cannot be known at compilation time"
    And the compiler should report 2 errors

  @v0_1_0
  Scenario: An async field cannot be built by Default
    Given an invalid container fixture "async_default"
    When the fixture is compiled
    Then compilation should fail with "field 'db' is async, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error should point at line 9 of the fixture
