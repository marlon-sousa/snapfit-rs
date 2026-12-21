Feature: Building transient fields afresh on every get

  As a Rust developer whose services hold state of their own for one use, such as a cart or a session
  I want to mark those fields #[transient] on the stable build
  So that every get builds a new value from the container's singletons, however the field says it is built

  @v0_4_0
  Scenario: A transient dependency is built fresh on every get and shares its singletons
    When the shop whose transient cart depends on the shop config is opened
    Then two carts should be different instances
    And both carts should reference the shop's config

  @v0_4_0
  Scenario: A transient factory builds a fresh value on every get from the container's singletons
    When the shop whose transient auth session is built by a factory from the shop config is opened
    Then every auth session should be built again by the factory from the shop's config

  @v0_4_0
  Scenario Outline: A transient is made again on every get, however its field says it is built
    When the ticket desks are opened
    Then every <field> ticket should be a new one, made by its <made_by>

    Examples:
      | field   | made_by     |
      | issued  | constructor |
      | printed | builder     |
      | blank   | default     |
      | leaf    | default     |

  @v0_4_0
  Scenario: A transient field is left out of the container's struct
    When the ticket desks are opened
    Then the leaf desk, whose one field is a transient, should take no memory

  @v0_4_0
  Scenario: A transient that depends on a transient gets a new value of it every time
    When the ticket desks are opened
    Then every receipt should hold a new ticket of its own

  @v0_4_0
  Scenario Outline: A transient that names its implementation is a new value of it on every get, dispatched statically or held as a trait object
    When the bank whose transient tellers name their implementations is opened
    Then every <field> teller should be a new <kind>

    Examples:
      | field   | kind    |
      | clerk   | clerk   |
      | machine | machine |
      | dynamic | clerk   |

  @v0_1_0 @regression
  Scenario: A transient feeds a transient its value and a singleton its provider, and factories can make trait objects
    Given a container where a transient price list feeds a transient quote and a singleton catalog
    When the container is instantiated
    Then every quote should get its own fresh price list
    And the catalog, built once, should make a fresh price list through its provider every time
    And the trait-object notifier made by its factory should send through "email:northwind"

  @v0_5_0 @regression
  Scenario: A transient whose new returns another type is one error at its field, however many transients receive it
    Given an invalid container fixture "transient_new_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 19 of the fixture should say "mismatched types"
    And every error should point at line 19 of the fixture
    And the compiler output should mention "expected `Session`, found `u32`"
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario: A transient's type written through a macro_rules! is one error at the macro's call, however many transients receive it
    Given an invalid container fixture "transient_new_returning_another_type_through_a_macro"
    When the fixture is compiled
    Then the error at line 36 of the fixture should say "mismatched types"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: Other mistakes in what builds a transient are one error, however many transients receive it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<message>"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                      | line | message                                                                        |
      | transient_new_taking_another_number_of_arguments_depended_on | 25   | this function takes 1 argument but 0 arguments were supplied                   |
      | fallible_transient_new_returning_no_result_depended_on       | 24   | the field is fallible, so what builds it must return a `Result`, not `Session` |

  @v0_5_0 @regression
  Scenario Outline: More mistakes in what builds a transient are one error each, however many places build it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And the compiler should report <count> errors

    Examples:
      | fixture                                                    | line | count |
      | transient_builder_finishing_another_type_depended_on       | 12   | 1     |
      | transient_new_returning_another_type_received_by_providers | 13   | 1     |
      | transient_passed_to_two_setters_returning_another_type     | 17   | 1     |

  @v0_5_0
  Scenario Outline: A transient of another form whose function returns another type is one error, however many transients receive it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                           | line |
      | trait_object_transient_implementation_returning_another_type_depended_on          | 13   |
      | arc_transient_new_returning_another_type_depended_on                              | 12   |
      | dispatched_transient_new_returning_another_type_depended_on                       | 14   |
      | arc_dispatched_transient_new_returning_another_type_depended_on                   | 15   |
      | async_transient_new_returning_another_type_depended_on                            | 11   |
      | async_fallible_transient_new_returning_another_type_depended_on                   | 17   |
      | transient_fallible_by_field_defaults_returning_another_type_depended_on           | 18   |
      | transient_async_and_fallible_by_field_defaults_returning_another_type_depended_on | 17   |
      | async_transient_builder_finishing_another_type_depended_on                        | 14   |

  @v0_5_0 @regression
  Scenario Outline: A fallible transient, or one with a raw name, whose function returns another type is one error where its call is written, however many transients receive it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                       | line |
      | fallible_transient_new_returning_another_type                 | 13   |
      | fallible_transient_new_returning_another_type_depended_on     | 17   |
      | raw_named_transient_new_returning_another_type_depended_on    | 11   |
      | fallible_transient_builder_finishing_another_type_depended_on | 20   |

  @v0_5_0
  Scenario Outline: A transient whose type holds an impl Trait is one error at its type, however many transients receive it, in sync or async code
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "`impl Trait` is not allowed in paths"
    And every error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                             | line |
      | impl_trait_transient_built_by_a_constructor_depended_on                             | 15   |
      | impl_trait_transient_built_by_a_constructor_received_by_an_async_transient          | 15   |
      | impl_trait_transient_built_by_a_builder_received_by_an_async_transient              | 12   |
      | impl_trait_transient_receiving_an_async_transient                                   | 17   |
      | arc_impl_trait_transient_received_by_an_async_transient                             | 13   |
      | fallible_impl_trait_transient_built_by_a_constructor_received_by_an_async_transient | 21   |
      | impl_trait_and_type_macro_transient_received_by_an_async_transient                  | 19   |

  @v0_5_0
  Scenario Outline: A transient that is not async, whose type holds an impl Trait and that names its implementation, is one error at its implementation, also when an async transient receives it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And every error should point at line 11 of the fixture
    And on rustc 1.97 or newer, the compiler output should not mention ".await"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                                   |
      | impl_trait_transient_implementation_returning_another_type_received_by_an_async_transient |
      | impl_trait_transient_implementation_with_an_async_new_received_by_an_async_transient      |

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

  @v0_5_0
  Scenario: An async transient that names its implementation, whose async new returns another type, is one error at its implementation, however many transients receive it
    Given an invalid container fixture "async_transient_implementation_returning_another_type_depended_on"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "mismatched types"
    And the compiler output should mention "expected `Counter`, found `u64`"
    And every error should point at line 12 of the fixture
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario: Transients passing on an owned and a borrowed context are one error each, however many transients receive them
    Given an invalid container fixture "transient_new_returning_another_type_with_contexts"
    When the fixture is compiled
    Then the error at line 18 of the fixture should say "mismatched types"
    And the error at line 24 of the fixture should say "mismatched types"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: Several mistakes in what builds transients are one error each, however many transients receive them
    Given an invalid container fixture "several_mistakes_in_transients_depended_on"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "mismatched types"
    And the error at line 15 of the fixture should say "mismatched types"
    And the error at line 17 of the fixture should say "this function takes 3 arguments but 2 arguments were supplied"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario Outline: A transient whose new does not take what it lists in deps is one error, which rustc labels at the transient
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<message>"
    And the compiler output should mention "<label>"
    And the compiler should report 1 errors

    Examples:
      | fixture                                               | line | message                                                        | label                                     |
      | transient_new_taking_one_more_argument_than_its_deps  | 15   | this function takes 3 arguments but 2 arguments were supplied | argument #1 of type `u8` is missing       |
      | transient_new_taking_its_deps_in_another_order        | 17   | arguments to this function are incorrect                      | expected `Index`, found `Matcher`         |
      | transient_new_taking_another_type_than_its_dependency | 31   | mismatched types                                               | arguments to this function are incorrect |

  @v0_5_0 @regression
  Scenario Outline: A transient received as its provider where its dependent's new wants its value is reported at the transient's type
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "mismatched types"
    And every error should point at line 10 of the fixture
    And the compiler output should mention "arguments to this function are incorrect"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                                       |
      | transient_received_as_its_provider_where_its_value_is_wanted                  |
      | borrowed_context_transient_received_as_its_provider_where_its_value_is_wanted |

  # The container's hidden function writes a type macro once, so every place that checks the value writes the same diagnostic (#301).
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
