Feature: Choosing how a field is built

  As a Rust developer whose dependency is not built by its type's new
  I want one build setting that says how the container builds the field, down to a factory I write myself
  So that the container calls the right code, with each dependency of a factory passed by name, and the compiler checks the names

  @v0_1_0
  Scenario: A field is built by Default, or by a constructor with another name
    When the books whose tax rates are built by Default and whose ledger is opened by its open constructor are instantiated
    Then the ledger should be opened by open with the container's own default tax rates

  @v0_1_0 @regression
  Scenario: Build settings and deps passed through a macro_rules! are read as if written by hand
    When the office declared by a macro_rules! that passes its leaf_build, deps and constructor as expressions is instantiated
    Then its settings should be built by Default and its mailer connected to them

  @v0_1_0 @regression
  Scenario: An Arc field whose type a macro_rules! passes as a type is built inside its Arc
    When the front desk whose mailer's Arc type a macro_rules! passes as a type is instantiated
    Then its mailer should be connected inside its Arc to the container's settings

  @v0_1_0
  Scenario: A factory receives two dependencies of the same type by name, whatever order deps lists them in
    When the shop whose order store is built by a factory from write_db and read_db is instantiated
    Then the order store should read from the container's read_db and write to its write_db
    And the order store should be built once and shared

  @v0_1_0
  Scenario: A factory builds a trait-object field that other fields depend on
    When the store whose trait-object payments field is built by a factory is instantiated
    Then the checkout should charge through the factory's gateway, reading "northwind charged 250 cents in the sandbox"

  @v0_1_0
  Scenario: A container builds every field without deps or a build of its own as its leaf_build says
    When the billing container whose leaves are built by Default is instantiated
    Then its leaves should be built by Default, its mailer by its own constructor, and its invoicer by new

  @v0_1_0
  Scenario: A container's leaf_build can name a constructor for every leaf
    When the archive container whose leaf_build is constructor(open) is instantiated
    Then its leaves should be opened by open, and its leaf that says build = default should not be

  @v0_1_0
  Scenario: A bad leaf_build is reported together with the container's other bad settings
    Given an invalid container fixture "several_container_settings"
    When the fixture is compiled
    Then compilation should fail with "concurrent_build takes true or false, not "yes"; write concurrent_build = true, or concurrent_build = false"
    And compilation should fail with "leaf_build = factory cannot build the container's fields that have no deps"
    And the compiler should report 2 errors
    And the error should point at line 6 of the fixture

  @v0_5_0 @regression
  Scenario: Several settings a field's attribute does not know are refused one error each
    Given an invalid container fixture "several_unknown_settings_on_a_field"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "field 'config': #[singleton] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async and fallible"
    And the error at line 14 of the fixture should say "field 'config': #[singleton] has no setting 'other'; its settings are deps, build, implementation, implementations, async and fallible"
    And the compiler output should not mention "Multiple errors"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: Two settings on the container and two on each field that the attributes do not know are refused one error each
    Given an invalid container fixture "two_unknown_settings_on_the_container_and_on_each_field"
    When the fixture is compiled
    Then the error at line 7 of the fixture should say "the container has no setting 'mode'; its settings are crate, concurrent_build and field_defaults"
    And the error at line 7 of the fixture should say "the container has no setting 'leaf_build'; its settings are crate, concurrent_build and field_defaults"
    And the error at line 9 of the fixture should say "field 'config': #[singleton] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async and fallible"
    And the error at line 9 of the fixture should say "field 'config': #[singleton] has no setting 'other'; its settings are deps, build, implementation, implementations, async and fallible"
    And the error at line 11 of the fixture should say "field 'db': #[transient] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async, fallible, context and error"
    And the error at line 11 of the fixture should say "field 'db': #[transient] has no setting 'other'; its settings are deps, build, implementation, implementations, async, fallible, context and error"
    And the compiler should report 6 errors

  @v0_5_0
  Scenario Outline: A value written with no setting's name is refused at itself, each time it is written
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<message>"
    And the compiler should report <count> errors

    Examples:
      | fixture                                        | line | message                                                  | count |
      | two_literals_on_the_container                  | 5    | Unexpected meta-item format `literal`                    | 2     |
      | two_literals_and_an_unknown_setting_on_a_field | 7    | field 'config': Unexpected meta-item format `literal`    | 3     |
      | two_literals_and_an_unknown_setting_on_a_field | 7    | field 'config': #[singleton] has no setting 'bogus'; its | 3     |

  @v0_5_0
  Scenario: A setting that nothing takes there is refused at itself each time it is written, naming only the settings that work there
    Given an invalid container fixture "unknown_settings_each_on_its_line"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "the container has no setting 'mode'; its settings are crate, concurrent_build and field_defaults"
    And the error at line 12 of the fixture should say "the container has no setting 'mode'; its settings are crate, concurrent_build and field_defaults"
    And the error at line 13 of the fixture should say "the container has no setting 'concurent_build'; did you mean concurrent_build?"
    And the error at line 14 of the fixture should say "the container has no setting 'parrent'; its settings are crate, concurrent_build and field_defaults"
    And the error at line 16 of the fixture should say "field_defaults has no setting 'build'; its settings are leaf_build, async and fallible"
    And the error at line 17 of the fixture should say "field_defaults has no setting 'falible'; did you mean fallible?"
    And the error at line 18 of the fixture should say "field_defaults has no setting 'falible'; did you mean fallible?"
    And the error at line 19 of the fixture should say "Unexpected meta-item format `literal`"
    And the error at line 24 of the fixture should say "field 'config': #[singleton] has no setting 'contxt'; its settings are deps, build, implementation, implementations, async and fallible"
    And the error at line 25 of the fixture should say "field 'config': #[singleton] has no setting 'leaf_build'; its settings are deps, build, implementation, implementations, async and fallible"
    And the error at line 29 of the fixture should say "field 'report': #[transient] has no setting 'contxt'; did you mean context?"
    And the error at line 30 of the fixture should say "field 'report': #[transient] has no setting 'mode'; its settings are deps, build, implementation, implementations, async, fallible, context and error"
    And the error at line 31 of the fixture should say "field 'report': #[transient] has no setting 'mode'; its settings are deps, build, implementation, implementations, async, fallible, context and error"
    And the compiler should report 13 errors

  @v0_1_0 @regression
  Scenario: A bad build, leaf_build or concurrent_build is reported beside a setting the attribute does not know
    Given an invalid container fixture "unreadable_build_settings"
    When the fixture is compiled
    Then compilation should fail with "the container has no setting 'bogus'; its settings are crate, concurrent_build and field_defaults"
    And compilation should fail with "concurrent_build takes true or false, not "yes"; write concurrent_build = true, or concurrent_build = false"
    And compilation should fail with "leaf_build = frobnicate cannot build the container's fields that have no deps"
    And compilation should fail with "field 'cache': #[singleton] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async and fallible"
    And compilation should fail with "build = frobnicate on field 'cache' is not a way to build a field"
    And the compiler should report 5 errors
    And the error should point at line 7 of the fixture
    And the error should point at line 12 of the fixture

  @v0_1_0 @regression
  Scenario: Each container setting written again is refused in snapfit's words, and each copy is still checked
    Given an invalid container fixture "container_settings_repeated"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 12 of the fixture should say "the setting 'introspection' is written more than once; keep one"
    And the error at line 12 of the fixture should say "introspection takes true or false, not "on"; write introspection = false, or leave introspection out"
    And the error at line 13 of the fixture should say "the setting 'field_defaults' is written more than once; keep one"
    And the error at line 14 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 15 of the fixture should say "the setting 'introspection' is written more than once; keep one"
    And the error at line 15 of the fixture should say "introspection takes true or false, not 3; write introspection = false, or leave introspection out"
    And the compiler output should not mention "Duplicate field"
    And the compiler should report 7 errors

  @v0_4_0
  Scenario: Settings that cannot be counted one way leave their errors at the container's name or the field's attribute
    Given an invalid container fixture "container_settings_counted_apart"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 14 of the fixture should say "concurrent_build takes true or false, not a < b"
    And the error at line 14 of the fixture should say "introspection takes true or false, not c > ::D; write introspection = false, or leave introspection out"
    And the error at line 17 of the fixture should say "field 'cache': the setting 'fallible' is written more than once; keep one"
    And the error at line 17 of the fixture should say "build = a < b on field 'cache' is not a way to build a field"
    And the error at line 17 of the fixture should say "field 'cache': 'deps = c > ::D' is not a list of fields"
    And the compiler should report 6 errors

  @v0_1_0 @regression
  Scenario: Each container setting written with no value is refused in snapfit's words
    Given an invalid container fixture "container_settings_without_value"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "the setting 'crate' needs a value, such as crate = snapfit"
    And the error at line 9 of the fixture should say "the setting 'concurrent_build' needs a value, such as concurrent_build = true"
    And the error at line 10 of the fixture should say "the setting 'field_defaults' needs a value, such as field_defaults(leaf_build = default)"
    And the compiler output should not mention "Unexpected meta-item"
    And the compiler should report 3 errors

  @v0_1_0 @regression
  Scenario: A parent written with no value is refused as the planned feature it is
    Given an invalid container fixture "container_parent_without_value"
    When the fixture is compiled
    Then compilation should fail with "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the compiler output should not mention "Unexpected meta-item"
    And the error should point at line 8 of the fixture
    And the compiler should report 1 errors

  @v0_1_0 @regression
  Scenario: A field setting written again, or with no value, is refused in snapfit's words at the setting
    Given an invalid container fixture "field_settings_repeated_and_without_value"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "the setting 'build' on field 'config' needs a value, such as build = default"
    And the error at line 18 of the fixture should say "field 'cache': the setting 'deps' is written more than once; keep one"
    And the error at line 20 of the fixture should say "field 'cache': the setting 'fallible' is written more than once; keep one"
    And the error at line 21 of the fixture should say "field 'cache': the setting 'deps' is written more than once; keep one"
    And the error at line 26 of the fixture should say "field 'report': the setting 'deps' is written more than once; keep one"
    And the compiler should report 5 errors

  @v0_1_0 @regression
  Scenario Outline: A constructor with nothing in its brackets is refused as one that names no function
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "build = constructor on field 'db' needs the function's name, such as build = constructor(connect)"
    And the compiler should report 1 errors
    And the error should point at line 8 of the fixture

    Examples:
      | fixture                         |
      | constructor_with_empty_brackets |
      | constructor_with_empty_quotes   |

  @v0_1_0 @regression
  Scenario: A message names snapfit's raw words without the r# and quotes the user's own as written
    Given an invalid container fixture "raw_words_in_messages"
    When the fixture is compiled
    Then the error at line 7 of the fixture should say "leaf_build = factory cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open)"
    And the error at line 11 of the fixture should say "builder(r#strat = begin) on field 'report' cannot be read; builder takes start and finish, each with a function's name, such as builder(start = new_builder, finish = done)"
    And the error at line 13 of the fixture should say "field 'ledger': #[singleton] has no setting 'bulid'; did you mean build?"
    And the compiler should report 3 errors

  @v0_1_0
  Scenario Outline: A build setting that cannot be followed is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture

    Examples:
      | fixture            | line | expected_error                                                                                                                                                  |
      | default_with_deps  | 15   | field 'rates' is built with build = default, which takes no dependencies; remove its deps, or build it another way                                              |
      | invalid_leaf_build | 6    | leaf_build = factory cannot build the container's fields that have no deps; write leaf_build = default, or leaf_build = constructor with the function's name in brackets, such as leaf_build = constructor(open) |
      | unknown_build      | 8    | build = factroy on field 'db' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(factroy) to call a function of that name |
      | quoted_build       | 9    | build "default" on field 'rates' must be written without quotes: build = default |
      | constructor_without_name | 8 | build = constructor on field 'db' needs the function's name, such as build = constructor(connect) |
      | not_a_build        | 8    | build = Database::connect on field 'db' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(connect) |

  @v0_1_0
  Scenario: A misspelt input of a factory is a compile error naming the inputs struct
    Given an invalid container fixture "factory_input_misnamed"
    When the fixture is compiled
    Then compilation should fail with "struct `ShopOrdersInputs` does not have a field named `reed_db`"
    And the error should point at line 25 of the fixture

  @v0_1_0
  Scenario: A factory field whose trait is not implemented is a compile error naming the trait
    Given an invalid container fixture "factory_not_implemented"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `Shop: ShopFactories` is not satisfied"
    And the error should point at line 9 of the fixture

  @v0_1_0
  Scenario Outline: The settings that build replaced are gone
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 8 of the fixture

    Examples:
      | fixture                     | expected_error                                                                                                               |
      | removed_builder             | #[singleton] has no setting 'builder'; did you mean build?                                                                   |
      | removed_constructor_setting | #[singleton] has no setting 'constructor'; its settings are deps, build, implementation, implementations, async and fallible |

  @v0_5_0 @regression
  Scenario Outline: A field built by a call that returns a Result or an Option the field does not take is one error at the field, with no edit after the container's attribute or inside the user's type
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should mention "<label>"
    And the compiler output should not mention "REASON"
    And the compiler output should not mention "`?` operator"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                | line | label                                      |
      | singleton_returning_a_result                           | 12   | expected `Clock`, found `Result<Clock,     |
      | singleton_held_as_a_value_returning_a_result           | 12   | expected `Clock`, found `Result<Clock,     |
      | singleton_returning_an_option                          | 12   | expected `Clock`, found `Option<Clock>`    |
      | singleton_built_by_a_constructor_returning_a_result    | 12   | expected `Clock`, found `Result<Clock,     |
      | singleton_built_by_a_builder_returning_a_result        | 13   | expected `Clock`, found `Result<Clock,     |
      | singleton_built_by_a_default_finish_returning_a_result | 13   | expected `Clock`, found `Result<Clock,     |
      | singleton_built_by_leaf_build_returning_a_result       | 12   | expected `Clock`, found `Result<Clock,     |
      | singleton_through_a_macro_returning_a_result           | 19   | expected `Clock`, found `Result<Clock,     |
      | transient_returning_a_result                           | 11   | expected `Clock`, found `Result<Clock,     |
      | transient_with_a_context_returning_a_result            | 11   | expected `Receipt`, found `Result<Receipt, |
      | transient_depended_on_returning_a_result               | 13   | expected `Clock`, found `Result<Clock,     |
      | fallible_singleton_returning_a_result_of_a_result      | 12   | expected `Clock`, found `Result<Clock,     |

  @v0_5_0 @regression
  Scenario: Each field built by a call that returns a Result or an Option it does not take is its own error, with no edit after the container's attribute
    Given an invalid container fixture "fields_returning_results"
    When the fixture is compiled
    Then the error at line 20 of the fixture should say "mismatched types"
    And the error at line 22 of the fixture should say "mismatched types"
    And the error at line 24 of the fixture should say "mismatched types"
    And the compiler output should not mention "REASON"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: A transient built by a call that returns another type is one error at its type, not one more for the transient that lists it
    Given an invalid container fixture "transient_depended_on_returning_another_type"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "mismatched types"
    And every error should point at line 11 of the fixture
    And the compiler output should not mention "arguments to this function are incorrect"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: Each field of a concurrent container built by a call that returns a Result or an Option it does not take is its own error, with no edit inside the user's code
    Given an invalid container fixture "fields_of_a_concurrent_container_returning_results"
    When the fixture is compiled
    Then the error at line 22 of the fixture should say "mismatched types"
    And the error at line 24 of the fixture should say "mismatched types"
    And the error at line 28 of the fixture should say "mismatched types"
    And the compiler output should not mention "REASON"
    And the compiler output should not mention "`?` operator"
    And the compiler output should not mention ".await"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: An async concurrent container written by a macro reports each field whose call returns a Result it does not take once, at the type passed to the macro, with no edit inside the user's code
    Given an invalid container fixture "async_concurrent_container_through_a_macro_returning_results"
    When the fixture is compiled
    Then the error at line 25 of the fixture should say "mismatched types"
    And every error should point at line 25 of the fixture
    And the compiler output should not mention "REASON"
    And the compiler output should not mention "`?` operator"
    And the compiler output should not mention ".await"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario Outline: A transient whose type is or holds a type macro, built by a call that returns a Result it does not take, is one error at its type with no edit inside the user's code
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "mismatched types"
    And every error should point at line <line> of the fixture
    And the compiler output should not mention "REASON"
    And the compiler should report 1 errors

    Examples:
      | fixture                                                       | line |
      | transient_through_a_type_macro_returning_a_result             | 13   |
      | transient_through_a_type_macro_depended_on_returning_a_result | 15   |
      | nested_type_macro_transient_depended_on_returning_a_result    | 18   |
