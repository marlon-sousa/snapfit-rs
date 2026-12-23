Feature: Swapping a field for another implementation of its trait

  As a Rust developer whose containers choose which implementation of a trait each one uses
  I want the services that depend on that field to keep their code when a container swaps it
  So that a swap changes the container that makes it, and no service

  @v0_2_0
  Scenario Outline: A field typed as the trait object is built by the implementation it names, and every service built from it takes the trait object
    When the desk that reads from <source> is opened
    Then its reader getter should return the trait object, reading from <source>
    And its report, built by new, should read from <source>
    And its digest, built by its builder, should read from <source>
    And its summary, built by a factory from the trait object, should read from <source>

    Examples:
      | source |
      | disk   |
      | memory |

  @v0_2_0
  Scenario: A container written by a macro_rules! builds the implementation the macro passes
    When the desk that a macro_rules! writes, reading from disk, is opened
    Then its reader getter should return the trait object, reading from disk
    And its report, built by new, should read from disk
    And its digest, built by its builder, should read from disk
    And its summary, built by a factory from the trait object, should read from disk

  @v0_2_0 @regression
  Scenario: Clippy does not lint the code snapfit writes for an implementation that is not Send and Sync
    Given a container fixture "implementation_not_send" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_2_0 @regression
  Scenario Outline: A container written by a macro_rules! builds the implementation it passes as tokens
    When the desks whose implementation a macro_rules! passes as tokens are opened
    Then the desk whose implementation is passed as <form> should read from disk

    Examples:
      | form           |
      | a token tree   |
      | an identifier  |
      | a whole struct |

  @v0_2_0 @regression
  Scenario: A field whose Arc of the trait object a macro_rules! passes as a type is built from its implementation
    When the desk whose field type a macro_rules! passes as a type is opened
    Then its reader, built from its implementation, should read from disk

  @v0_2_0
  Scenario Outline: An implementation is built the way the field's build, or the container's leaf_build, says
    When the desks whose readers are built from their implementation in every way are opened
    Then the reader <reader> should read from "<source>"

    Examples:
      | reader    | source                     |
      | opened    | shelf opened               |
      | defaulted | shelf by default           |
      | built     | shelf built by its builder |
      | checked   | shelf checked              |
      | leaf      | shelf by default           |

  @v0_2_0
  Scenario: A fallible implementation that fails is returned by try_new, naming its field
    When the desks whose readers are built from their implementation in every way are opened
    Then the locked desk should fail at its field reader, with the error "the shelf is locked" as its source

  @v0_2_0 @regression
  Scenario: An implementation that is neither Send nor Sync is built into the field's Arc
    When the desk whose reader is neither Send nor Sync is opened
    Then its local reader should read from disk

  @v0_2_0
  Scenario Outline: An implementation written in a way snapfit cannot follow is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 24 of the fixture
    And the compiler should report <errors> errors

    Examples:
      | fixture                      | errors | expected_error |
      | bare_implementation          | 1      | field 'reader': implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway |
      | parenthesised_implementation | 1      | field 'reader': 'implementation(DiskReader)' writes its type in parentheses; write it after an equals sign: implementation = DiskReader |
      | quoted_implementation        | 1      | field 'reader': implementation takes a type, not a string; write it unquoted: implementation = DiskReader |
      | implementation_impl_trait    | 1      | field 'reader': 'impl Reader' is not a type the container can build; write the type in full, such as implementation = StripeGateway |
      | implementation_inferred      | 1      | field 'reader': 'Arc<_>' is not a type the container can build; write the type in full, such as implementation = StripeGateway |
      | implementation_trait_object  | 1      | field 'reader': 'dyn Reader' is not a type the container can build; write the type in full, such as implementation = StripeGateway |
      | implementation_not_a_type    | 1      | field 'reader': '3' is not a type the container can build; write the type in full, such as implementation = StripeGateway |
      | repeated_implementation      | 2      | field 'reader': implementation is given more than once; give the field one type to build |

  @v0_3_0 @regression
  Scenario Outline: An implementation whose type syn cannot read inside a group is refused beside the field's other problems
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And compilation should fail with "field 'reader': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error should point at line 24 of the fixture
    And the compiler should report 2 errors
    And the compiler output should not mention "unexpected token"

    Examples:
      | fixture                         | expected_error |
      | implementation_malformed_type   | field 'reader': '(a b)' is not a type the container can build; write the type in full, such as implementation = StripeGateway |
      | implementations_malformed_entry | field 'reader': '(a b)' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite] |

  @v0_3_0
  Scenario Outline: A service that keeps the trait object inside its own type is built by its constructor
    When the desks whose services keep the reader's trait object inside their own type are opened
    Then its service kept as <form> should read from disk

    Examples:
      | form                                   |
      | an Arc built by new                    |
      | a value built by a constructor         |
      | an Arc a macro_rules! passes as a type |

  @v0_2_0
  Scenario Outline: An implementation on a field that cannot be built from it is refused at the field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 24 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                             | expected_error |
      | implementation_without_trait_object | field 'reader' names an implementation, but its type holds no trait object; write the trait object as the field's type, such as Arc<dyn PaymentGateway>, or remove implementation |
      | implementation_outside_arc          | field 'reader' names an implementation, but holds its trait object in something other than an Arc; write the field as an Arc of the trait object, such as Arc<dyn PaymentGateway>, or remove implementation and build the field with build = factory |
      | implementation_with_factory         | field 'reader' names an implementation and is built with build = factory, which returns the field itself; remove implementation, or remove build = factory so that the container builds the implementation |

  @v0_3_0
  Scenario: An implementation on a field that keeps its trait object inside another type is refused at the field
    Given an invalid container fixture "implementation_kept_inside"
    When the fixture is compiled
    Then compilation should fail with "field 'reader' names an implementation, but keeps its trait object inside another type, whose own constructor takes it; give the trait object a field of its own, such as Arc<dyn PaymentGateway> with its implementation, and list that field in deps, or remove implementation"
    And the error should point at line 24 of the fixture
    And the compiler should report 1 errors

  @v0_2_0
  Scenario: An implementation that does not implement the field's trait is a compile error
    Given an invalid container fixture "implementation_not_implemented"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `Notebook: Reader` is not satisfied"
    And the error should point at line 32 of the fixture
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: A transient trait-object field is built afresh from the implementation it names
    When the desk whose transient reader names its implementation is opened
    Then every get of its reader should build a new trait object, reading from disk
    And its ledger should open a new reader through the reader's provider every time, reading from disk

  @v0_5_0
  Scenario Outline: An async field whose function returns another type than its implementation is one compile error at the implementation, even when that type implements the trait too
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                 | line |
      | async_implementation_new_returning_another_type                                         | 11   |
      | async_fallible_implementation_returning_another_type                                    | 11   |
      | async_implementation_transient_returning_another_type_depended_on                       | 15   |
      | async_fallible_implementation_transient_returning_another_type_depended_on              | 13   |
      | type_macro_implementation_async_singleton_returning_another_type_depended_on            | 14   |
      | async_implementation_constructor_returning_another_type                                 | 11   |
      | async_implementation_impl_future_returning_another_type                                 | 11   |
      | async_by_field_defaults_implementation_returning_another_type                           | 11   |
      | async_leaf_build_implementation_returning_another_type                                  | 11   |
      | async_dispatched_implementation_returning_another_type                                  | 15   |
      | async_dispatched_arc_implementation_returning_another_type                              | 14   |
      | async_dispatched_implementation_transient_returning_another_type_depended_on            | 17   |
      | async_context_implementation_transient_returning_another_type_depended_on               | 14   |
      | async_concurrent_fallible_implementation_joined_returning_another_type                  | 15   |
      | macro_written_async_implementation_returning_another_type                               | 18   |
      | macro_written_async_implementation_attribute_returning_another_type                     | 15   |

  @v0_5_0
  Scenario Outline: An async field naming its implementation whose function returns something else is one compile error at its attribute
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<says>"
    And the compiler output should mention "<mentions>"
    And every error should point at line <line> of the fixture
    And the compiler output should not mention "REASON"
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                  | line | says                                                                               | mentions                                                   |
      | async_generic_implementation_returning_another_type                      | 9    | mismatched types                                                                   | expected `Cache<u8>`, found `Cache<u16>`                   |
      | async_implementation_returning_a_future                                  | 9    | mismatched types                                                                   | expected `RemoteVault`, found future                       |
      | async_impl_trait_implementation_transient_returning_another_type         | 11   | mismatched types                                                                   | expected `Counter`, found `u64`                            |
      | type_macro_async_implementation_transient_received_by_an_async_transient | 11   | mismatched types                                                                   | expected `Counter`, found `u64`                            |
      | async_dispatched_arc_implementation_returning_a_result                   | 6    | mismatched types                                                                   | expected `RemoteVault`, found `Result<RemoteVault, Error>` |
      | async_implementation_not_a_future                                        | 11   | `LocalVault` is not a future                                                       | `LocalVault` is not a future                               |
      | async_fallible_implementation_not_a_result                               | 11   | the field is fallible, so what builds it must return a `Result`, not `RemoteVault` | not `RemoteVault`                                          |
      | async_fallible_implementation_transient_with_a_typed_error_not_a_result  | 11   | the field is fallible, so what builds it must return a `Result`, not `RemoteVault` | not `RemoteVault`                                          |
      | async_fallible_implementation_transient_with_another_error_and_value     | 17   | mismatched types                                                                   | found `Result<LocalVault, OtherError>`                     |

  @v0_5_0 @regression
  Scenario: A transient whose implementation is written through a type macro is one error at its implementation, however many transients receive it
    Given an invalid container fixture "type_macro_implementation_transient_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line 14 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: An async transient whose implementation is written through a type macro is one error at its implementation, however many transients receive it
    Given an invalid container fixture "type_macro_implementation_async_transient_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line 14 of the fixture
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario: A dispatched transient whose implementation is written through a type macro is one error at its implementation, however many transients receive it
    Given an invalid container fixture "type_macro_implementation_of_a_dispatched_transient_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 16 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line 16 of the fixture
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario: A transient whose implementation a macro_rules! passes as a type macro is one error at that type macro, however many transients receive it
    Given an invalid container fixture "type_macro_implementation_passed_by_macro_rules_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 27 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line 27 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: Several async fields whose functions return another type than their implementations are one compile error each, at their own implementation
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <first> of the fixture should say "mismatched types"
    And the error at line <second> of the fixture should say "mismatched types"
    And the compiler output should mention "<first_found>"
    And the compiler output should mention "<second_found>"
    And the compiler should report 2 errors

    Examples:
      | fixture                                                 | first | second | first_found                                | second_found                               |
      | async_implementations_returning_each_other              | 12    | 14     | expected `RemoteVault`, found `LocalVault` | expected `LocalVault`, found `RemoteVault` |
      | async_concurrent_implementations_returning_another_type | 14    | 16     | expected `RemoteVault`, found `LocalVault` | expected `LocalVault`, found `RemoteVault` |

  @v0_5_0
  Scenario: Several different mistakes in async fields naming their implementations are one compile error each, at their own field
    Given an invalid container fixture "several_async_implementation_mistakes"
    When the fixture is compiled
    Then the error at line 17 of the fixture should say "mismatched types"
    And the error at line 19 of the fixture should say "`SpareVault` is not a future"
    And the error at line 21 of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `BackupVault`"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: An async fallible implementation whose error does not convert is one compile error at each field's fallible word
    Given an invalid container fixture "async_fallible_implementation_error_not_converting"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "the trait bound `(): std::error::Error` is not satisfied"
    And the error at line 15 of the fixture should say "the trait bound `(): std::error::Error` is not satisfied"
    And the compiler output should not mention "cannot be known"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario Outline: A field whose function returns another type than its implementation is one compile error at the implementation, even when that type implements the trait too
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                               | line |
      | implementation_new_returning_another_implementation                   | 11   |
      | transient_implementation_new_returning_another_implementation         | 11   |
      | dispatched_implementation_new_returning_another_variant               | 15   |

  @v0_5_0
  Scenario Outline: An async field built by a builder whose finish returns another type than its implementation is one compile error at its finish value, or its builder word
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                | line |
      | async_implementation_builder_finishing_another_type                                    | 17   |
      | async_implementation_builder_with_a_finish_returning_another_type                      | 18   |
      | async_fallible_implementation_builder_with_a_finish_returning_another_type             | 19   |
      | async_implementation_transient_builder_with_a_finish_returning_another_type_depended_on | 22   |

  @v0_5_0 @regression
  Scenario Outline: A field built by a builder whose finish returns another type than its implementation is one compile error at its finish value, or its builder word
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And the compiler output should mention "expected `RemoteVault`, found `LocalVault`"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                               | line |
      | implementation_builder_finishing_another_implementation               | 16   |
      | implementation_builder_with_a_finish_returning_another_implementation | 17   |
