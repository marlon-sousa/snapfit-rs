Feature: Building transients whose types are type macros

  As a Rust developer whose transient's type or implementation is written by a type macro
  I want a mistake in how it is built reported once, at its type
  So that the errors I read are as many as my mistakes, however many places build the transient

  @v0_5_0
  Scenario Outline: A transient that is not async, whose type holds a type macro and that names its implementation, is one error where its call is written, also when an async transient receives it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                                           | line |
      | type_macro_transient_implementation_returning_another_type_received_by_an_async_transient                         | 11   |
      | type_macro_transient_implementation_with_an_async_new_received_by_an_async_transient                              | 11   |
      | fallible_type_macro_transient_implementation_returning_another_type_received_by_an_async_transient                | 11   |
      | type_macro_transient_implementation_builder_finishing_another_type_received_by_an_async_transient                 | 13   |
      | type_macro_transient_implementation_returning_another_type_joined_with_an_async_transient                         | 11   |
      | type_macro_transient_implementation_with_a_context_returning_another_type_received_by_an_async_transient          | 11   |
      | type_macro_transient_implementation_returning_another_type_received_by_a_singleton_and_an_async_transient         | 11   |
      | type_macro_transient_implementation_returning_another_type_through_macro_rules                                    | 11   |
      | type_macro_transient_implementation_returning_another_type_in_an_async_chain                                      | 11   |
      | type_macro_transient_implementation_fallible_by_field_defaults_returning_another_type                             | 10   |
      | type_macro_transient_implementation_with_a_borrowed_context_returning_another_type_received_by_an_async_transient | 11   |
      | type_macro_transient_implementation_returning_another_type_joined_twice                                           | 12   |

  @v0_5_0
  Scenario: A transient whose type holds a type macro and that names its implementation is one error, beside a dependent's own mistake
    Given an invalid container fixture "type_macro_transient_implementation_returning_another_type_with_a_dependent_mistake"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the error at line 12 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: Two transients whose types hold a type macro and that name their implementations are one error each, when an async transient receives both
    Given an invalid container fixture "two_type_macro_transient_implementations_returning_another_type_received_by_an_async_transient"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "mismatched types"
    And the error at line 16 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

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
      | type_macro_transient_builder_without_finish_building_another_type_depended_on              | 11   |
      | type_macro_transient_named_through_a_macro_new_returning_another_type_depended_on          | 12   |
      | type_macro_transient_passed_to_two_setters_new_returning_another_type                      | 16   |
      | type_macro_transient_new_returning_another_type_received_by_a_factory_and_a_transient     | 11   |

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
  Scenario: An async transient whose type macro writes Self in its own definition is refused at the field and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_async_transient"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the error at line 6 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient whose type holds a type macro writing Self in its own definition inside another type is refused at the field and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_inside_another_type_transient"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Wrapper<Tag<Shop>>`, found `Wrapper<Tag<ShopTagProvider>>`"
    And the error at line 7 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A trait-object transient naming its implementation, whose type macro writes Self in its own definition, still builds, its provider handing out a type named after the provider
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_trait_object_transient_naming_its_implementation"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "mismatched types"
    And the compiler output should mention "dyn Named<Tag<ShopTagProvider>>"
    And every error should point at line 15 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A transient whose Arc holds a type macro is one error at the field's type, however many transients receive it
    Given an invalid container fixture "type_macro_inside_an_arc_transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And every error should point at line 11 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A sync fallible transient with a typed error whose type is a type macro is one error at the field's type, however many transients receive it
    Given an invalid container fixture "type_macro_fallible_transient_with_a_typed_error_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And every error should point at line 13 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A fallible transient whose type macro writes Self in its own definition is refused at the field and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_fallible_transient"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the error at line 9 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient whose type macro writes Self in its own definition, received by a singleton through its provider, is refused at the field and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_received_by_a_singleton_through_its_provider"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the error at line 9 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient built by a builder without a finish, whose type macro writes Self in its own definition, is refused at the builder word and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_a_builder_without_finish"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the error at line 8 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient built by default whose type macro writes Self in its own definition is refused at the field when a transient receives it as the container's type
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_default_depended_on"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopCardProvider>`"
    And every error should point at line 11 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A transient built by default whose type macro writes Self in its own definition is refused in rustc's words when only the container's type has a default
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_default_for_the_container_only"
    When the fixture is compiled
    Then the error at line 5 of the fixture should say "the trait bound `Tag<ShopTagProvider>: Default` is not satisfied"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A trait-object transient whose type macro writes Self in its own definition is refused in rustc's words when its implementation implements the trait for the container's type only
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_trait_object_transient_implemented_for_the_container_only"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "the trait bound `Plain: Named<Tag<ShopTagProvider>>` is not satisfied"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: A transient whose type macro projects through Self in its own definition is refused in rustc's words, and where its call is written
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <macro> of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And the error at line <call> of the fixture should say "<second>"
    And on rustc older than 1.97, the error at line <container> of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And the compiler should report <count> errors, or <older> on rustc older than 1.97

    Examples:
      | fixture                                                                                    | macro | call | second                                          | container | count | older |
      | type_macro_writing_a_projection_of_self_in_its_definition_transient                        | 5     | 9    | named `new` found for type `_`                  | 6         | 2     | 3     |
      | type_macro_writing_a_projection_of_self_in_its_definition_transient_built_by_a_constructor | 5     | 8    | named `make` found for type `_`                 | 6         | 2     | 3     |
      | type_macro_writing_a_projection_of_self_in_its_definition_transient_built_by_a_builder     | 7     | 10   | named `start` found for type `_`                | 8         | 2     | 3     |
      | type_macro_writing_a_projection_of_self_in_its_definition_transient_built_by_a_factory     | 4     | 4    | the trait bound `Self: HasTag` is not satisfied | 5         | 2     | 3     |

  @v0_5_0
  Scenario: A transient built by default whose type macro projects through Self in its own definition is refused in rustc's words at the macro
    Given an invalid container fixture "type_macro_writing_a_projection_of_self_in_its_definition_transient_built_by_default"
    When the fixture is compiled
    Then the error at line 5 of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And on rustc older than 1.97, the error at line 6 of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And the compiler should report 1 errors, or 2 on rustc older than 1.97

  @v0_5_0
  Scenario: A transient whose implementation is a type macro projecting through Self in its own definition is refused in rustc's words, and at its implementation
    Given an invalid container fixture "type_macro_writing_a_projection_of_self_in_its_definition_implementation_transient"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And the error at line 11 of the fixture should say "named `new` found for type `_`"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A trait-object transient naming its implementation, whose type macro projects through Self in its own definition, is refused in rustc's words
    Given an invalid container fixture "type_macro_writing_a_projection_of_self_in_its_definition_trait_object_transient_naming_its_implementation"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And on rustc 1.97 or newer, the error at line 12 of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And on rustc older than 1.97, the error at line 9 of the fixture should say "the trait bound `ShopTagProvider: HasTag` is not satisfied"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A singleton whose type macro writes Self in its own definition is refused at the field for each transient that receives it
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_singleton_depended_on"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopCardProvider>`"
    And every error should point at line 12 of the fixture
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient built by a constructor whose type macro writes Self in its own definition is refused at the field, once for each provider that builds it, and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_a_constructor_depended_on"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopCardProvider>`"
    And the error at line 8 of the fixture should say "mismatched types"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A transient built by a builder whose type macro writes Self in its own definition is refused at the builder's finish, once for each provider that builds it, and at the container
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_a_builder_depended_on"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopTagProvider>`"
    And the compiler output should mention "expected `Tag<Shop>`, found `Tag<ShopCardProvider>`"
    And the error at line 10 of the fixture should say "mismatched types"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A transient built by a factory whose type macro writes Self in its own definition is refused in rustc's words where the factories trait writes it
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_transient_built_by_a_factory_depended_on"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "the size for values of type `Self` cannot be known"
    And the error at line 13 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A transient's error written by a type macro writing Self in its own definition is refused in rustc's words
    Given an invalid container fixture "type_macro_writing_self_in_its_definition_error_of_a_fallible_transient"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "`Shop` doesn't implement `Debug`"
    And the compiler should report 6 errors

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
  Scenario: Two transients typed by the same type macro are one error each, at their own types, however many transients receive both
    Given an invalid container fixture "one_type_macro_on_two_transients_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "mismatched types"
    And the error at line 12 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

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

  # rustc writes `()` for a type macro it cannot expand, which each transient that receives the field then refuses.
  @v0_5_0
  Scenario Outline: A transient whose type macro cannot be expanded is refused in rustc's words, and once more for each transient that receives it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "<message>"
    And the compiler output should mention "named `new` found for unit type `()`"
    And every error should point at line 10 of the fixture
    And the compiler should report 4 errors

    Examples:
      | fixture                                          | message                                                           |
      | misspelt_type_macro_transient_depended_on        | cannot find macro `sesion_type` in this scope                     |
      | type_macro_writing_nothing_transient_depended_on | macro expansion ends with an incomplete expression: expected type |

  @v0_5_0
  Scenario: A transient whose type macro names an unknown type is refused in rustc's words, once for each place that writes the type
    Given an invalid container fixture "type_macro_naming_an_unknown_type_transient_depended_on"
    When the fixture is compiled
    Then the error at line 6 of the fixture should say "cannot find type `Sesion` in this scope"
    And every error should point at line 6 of the fixture
    And the compiler should report 9 errors

  @v0_5_0 @regression
  Scenario: A singleton whose type macro names an unknown type is refused in rustc's words, once for each place that writes the type, with no type parameter suggested
    Given an invalid container fixture "misspelt_type_named_by_a_type_macro_in_a_singleton"
    When the fixture is compiled
    Then the error at line 6 of the fixture should say "cannot find type `Confg` in this scope"
    And the compiler output should not mention "you might be missing a type parameter"
    And every error should point at line 6 of the fixture
    And the compiler should report 6 errors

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

  @v0_5_0
  Scenario: Transients whose types or implementations are type macros, holding borrows, two left-out lifetimes or Self, compile through the container's hidden function with no clippy warning
    Given a container fixture "type_macro_transients_typed_where_they_are_built" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario: Transients typed through type macros are built afresh at every place that builds them
    When the kiosk whose transients are typed through type macros is opened
    Then every pass, from its getter, its provider or a visit, should be a new one, and every vault the remote one
