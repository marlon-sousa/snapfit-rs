Feature: Building transients whose types are type macros

  As a Rust developer whose transient's type or implementation is written by a type macro
  I want a mistake in how it is built reported once, at its type
  So that the errors I read are as many as my mistakes, however many places build the transient

  # The container's hidden function writes a type macro once, so every place that checks the value writes the same diagnostic.
  @v0_5_0 @regression
  Scenario Outline: A transient whose type is a type macro is one error at the field's type, however many transients receive it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should not mention "arguments to this function are incorrect"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                        | line |
      | type_macro_transient_new_returning_another_type_depended_on                    | 12   |
      | type_macro_transient_built_by_an_async_fn_depended_on                          | 10   |
      | type_macro_transient_new_returning_another_type_in_a_container_through_a_macro | 22   |

  @v0_5_0 @regression
  Scenario Outline: A transient whose type is a type macro is one error at its mistake, however it is built and whatever its type macro writes
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                    | line |
      | type_macro_transient_builder_finishing_another_type_received_by_transients_and_a_singleton | 13   |
      | type_macro_through_another_type_macro_transient_new_returning_another_type_depended_on     | 13   |
      | type_macro_transient_of_a_deprecated_container_new_returning_another_type_depended_on      | 12   |
      | type_macro_transient_with_two_left_out_lifetimes_new_returning_another_type_depended_on    | 10   |
      | type_macro_transient_built_by_a_constructor_returning_another_type_depended_on             | 10   |

  @v0_5_0
  Scenario Outline: An async transient whose type is a type macro is one error, with a context or under a concurrent build
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                        | line |
      | type_macro_async_fallible_transient_with_a_borrowed_context_returning_another_type_depended_on | 13   |
      | type_macro_async_transient_built_by_an_async_fn_received_by_concurrent_singletons              | 14   |

  @v0_5_0 @regression
  Scenario: A transient whose type is a type macro and whose new takes an argument and returns another type is one error for each mistake
    Given an invalid container fixture "type_macro_transient_new_taking_an_argument_and_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "this function takes 1 argument but 0 arguments were supplied"
    And the error at line 10 of the fixture should say "mismatched types"
    And the error at line 14 of the fixture should say "this function takes 1 argument but 2 arguments were supplied"
    And the compiler should report 3 errors

  # A type macro that writes Self in its own definition names the provider inside each provider's get, which snapfit cannot see.
  @v0_5_0
  Scenario: A transient whose type macro writes Self in its own definition is refused at the field and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the error at line 6 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient whose type macro writes Self in its own definition is refused at the field once more for each provider that builds it
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_depended_on"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopCardProvider>`"
    And the error at line 8 of the fixture should say "mismatched types"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A transient whose implementation is a type macro writing Self in its own definition is refused at the implementation, once for each provider that builds it
    Given an invalid container fixture "type_macro_implementation_writing_self_in_its_definition_transient_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopCardProvider>`"
    And every error should point at line 13 of the fixture
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A transient alone whose implementation is a type macro writing Self in its own definition is one error at the implementation
    Given an invalid container fixture "type_macro_implementation_writing_self_in_its_definition_transient"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And every error should point at line 11 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A transient built by default whose type macro writes Self in its own definition still builds, its provider handing out a type named after the provider
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_default"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And every error should point at line 11 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A fallible transient whose type is a type macro is one error at the field's type, however many transients receive it
    Given an invalid container fixture "type_macro_fallible_transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And every error should point at line 13 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A transient whose type macro writes a placeholder is refused in rustc's words, never as a type snapfit cannot infer
    Given an invalid container fixture "type_macro_writing_a_placeholder_transient_depended_on"
    When the fixture is compiled
    Then the error at line 4 of the fixture should say "is not allowed within types on item signatures"
    And the compiler output should not mention "type annotations needed"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: A transient whose type macro is given Self is one error at the field's type, however many transients receive it
    Given an invalid container fixture "type_macro_given_self_transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And every error should point at line 11 of the fixture
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario: Two transients whose types are type macros are one error each, at their own types, when a transient receives both
    Given an invalid container fixture "two_type_macro_transients_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And the error at line 15 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario Outline: An async transient whose type is a type macro is one error at the field's type, however many transients receive or join it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And every error should point at line 12 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                           |
      | type_macro_async_transient_new_returning_another_type_depended_on |
      | type_macro_async_transient_new_returning_another_type_joined      |

  @v0_5_0 @regression
  Scenario: A transient whose type holds a type macro inside another type is one error at the field's type, however many transients receive it
    Given an invalid container fixture "nested_type_macro_transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And every error should point at line 13 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: An async transient whose type holds a type macro inside another type is one error at the field's type, however many transients receive it
    Given an invalid container fixture "nested_type_macro_async_transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And every error should point at line 13 of the fixture
    And the compiler should report 1 errors

  # Each place calls the function through the type the macro writes, which rustc refuses once for each place.
  @v0_5_0
  Scenario Outline: A transient whose type macro holds an impl Trait is refused in rustc's words for each place that calls through it, and never as the type of a binding snapfit writes
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "`impl Trait` is not allowed in paths"
    And the compiler output should not mention "`impl Trait` is not allowed in the type of variable bindings"
    And every error should point at line <line> of the fixture
    And the compiler should report <count> errors

    Examples:
      | fixture                                                                   | line | count |
      | type_macro_holding_an_impl_trait_transient_received_by_an_async_transient | 10   | 1     |
      | type_macro_holding_an_impl_trait_transient_received_by_a_sync_transient   | 10   | 1     |
      | type_macro_naming_an_impl_trait_transient                                 | 3    | 2     |
      | type_macro_naming_an_impl_trait_transient_depended_on                     | 3    | 6     |

  @v0_5_0 @regression
  Scenario: A transient typed as a trait object is received as the field's type, not as its implementation
    Given an invalid container fixture "implementation_transient_received_as_its_implementation"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Arc<RemoteVault>`, found `Arc<dyn Vault>`"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: Transients whose types hold a borrow, name Self, are an impl Trait a factory builds or come through a macro are built where they are needed, with no clippy warning
    Given a container fixture "transients_typed_where_they_are_built" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario: Transients whose types or implementations are type macros, holding borrows, two left-out lifetimes or Self, compile through the container's hidden function with no clippy warning
    Given a container fixture "type_macro_transients_typed_where_they_are_built" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning
