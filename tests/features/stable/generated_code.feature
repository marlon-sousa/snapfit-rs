Feature: Generated code follows the container as written

  As a Rust developer declaring a snapfit container
  I want the generated code to reuse my types, attributes and visibility exactly as I wrote them
  So that any valid Rust field type works and mistakes are reported on the line that caused them

  @v0_1_0 @regression
  Scenario: Fields of plain, fully qualified and raw-identifier types are wired
    Given a container whose fields use plain, fully qualified and raw-identifier types
    When the container is instantiated
    Then the plain fields should be built with their own constructors
    And the database should hold the container's fully qualified config singleton
    And the field whose deps write config as r#config should hold that same config singleton

  @v0_1_0 @regression
  Scenario: A field named like a unit struct in scope does not clash with the generated code
    Given a container whose non-snake-case field is named like a unit struct in scope
    When the container is instantiated
    Then that field's getter should return the same singleton every time

  @v0_4_0 @regression
  Scenario: Unit structs named error, formatter and f in scope do not clash with the error enums and providers snapfit writes
    Given a container fixture "generated_names_in_scope" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_1_0 @regression
  Scenario: A container that writes snapfit's attributes, build words and builder keys as raw identifiers is read as if they were plain
    Given a container fixture "raw_words_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0 @regression
  Scenario: A crate that forbids the lints snapfit's generated items could trip compiles a container whose own names pass them
    Given a container fixture "forbidden_lints" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0 @regression
  Scenario: A deprecated dispatched trait, a deprecated method and a deprecated type the trait allows are forwarded without a warning
    Given a container fixture "deprecated_dispatched_method" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0 @regression
  Scenario Outline: A deprecated container or singleton warns nowhere in what snapfit writes
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

    Examples:
      | fixture                                              |
      | deprecated_container                                 |
      | deprecated_container_with_transients_of_every_shape  |

  @v0_5_0 @regression
  Scenario Outline: A deprecated function named in the setting of a deprecated singleton or container still warns
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report one warning, at line <line>, saying "use of deprecated associated function `Config::read`: use Config::loaded"

    Examples:
      | fixture                                                | line |
      | deprecated_function_in_a_setting                       | 18   |
      | deprecated_function_in_a_deprecated_container_setting  | 20   |

  @v0_5_0 @regression
  Scenario Outline: The user's own use of a deprecated singleton or container still warns
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report one warning, at line <line>, saying "<warning>"

    Examples:
      | fixture                                                 | line | warning                                                |
      | deprecated_singleton_read_by_the_user                   | 20   | use of deprecated field `Store::config`: use the cart  |
      | deprecated_container_used_by_the_user                   | 18   | use of deprecated struct `Shop`: use Store             |
      | deprecated_container_factories_implemented_by_the_user  | 13   | use of deprecated struct `Shop`: use Store             |

  @v0_5_0
  Scenario Outline: A crate that forbids deprecated and deprecates what snapfit writes from is refused by rustc at its deprecated
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "allow(deprecated) incompatible with previous forbid"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                 | line |
      | forbidden_deprecated_container          | 12   |
      | forbidden_deprecated_singleton          | 15   |
      | forbidden_deprecated_dispatched_method  | 9    |

  @v0_5_0
  Scenario: A container and a singleton marked deprecated twice are refused by rustc alone
    Given an invalid container fixture "repeated_deprecated_container"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "multiple `deprecated` attributes"
    And the error at line 15 of the fixture should say "multiple `deprecated` attributes"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A deprecated container with a mistake reports the mistake alone
    Given an invalid container fixture "deprecated_container_with_an_unknown_dependency"
    When the fixture is compiled
    Then the error at line 18 of the fixture should say "unknown dependency 'missing' on field 'config'"
    And the compiler should report 1 errors
    And the compiler output should not mention "use of deprecated"

  @v0_5_0 @regression
  Scenario Outline: A refused container whose implementation names Self reports its mistake alone
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line 29 of the fixture should say "has no setting 'bogus'"
    And the compiler should report 1 errors
    And the compiler output should not mention "use of deprecated"

    Examples:
      | fixture                                                      |
      | refused_container_with_self_in_an_implementation             |
      | refused_deprecated_container_with_self_in_an_implementation  |

  @v0_5_0 @regression
  Scenario: A refused container deprecated through cfg_attr whose implementations and trait argument name Self reports each mistake alone
    Given an invalid container fixture "refused_cfg_attr_deprecated_container_with_self_in_an_implementation"
    When the fixture is compiled
    Then the error at line 42 of the fixture should say "has no setting 'bogus'"
    And the error at line 44 of the fixture should say "has no setting 'also_bogus'"
    And the compiler should report 2 errors
    And the compiler output should not mention "use of deprecated"

  @v0_5_0
  Scenario Outline: A type named like the hidden alias of a deprecated container is a name rustc reports as defined twice
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <twice> of the fixture should say "the name `__SnapfitShop` is defined multiple times"
    And the error at line <field> of the fixture should say "no field `config` on type `&__SnapfitShop`"
    And the error at line <field> of the fixture should say "struct `__SnapfitShop` has no field named `config`"
    And the compiler output should mention "previous definition of the type `__SnapfitShop` here"
    And the compiler should report 3 errors

    Examples:
      | fixture                                                  | twice | field |
      | deprecated_container_after_a_type_named_like_its_alias   | 14    | 16    |
      | deprecated_container_before_a_type_named_like_its_alias  | 17    | 14    |

  @v0_5_0
  Scenario: A crate that forbids deprecated is told at each deprecated of a container and its singletons
    Given an invalid container fixture "forbidden_deprecated_container_and_singletons"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 11 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 14 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A builder's finish passed through a macro_rules! builds the field it checks, in sync, async and concurrent containers and in a transient an async getter receives
    Given a container fixture "builder_finish_passed_through_a_macro" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_4_0 @regression
  Scenario: A type written raw in one place and plain in another is one type, for a dispatched type's implementations and for a context
    Given a container fixture "raw_type_names" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_1_0 @regression
  Scenario Outline: Derives on the container are kept whichever side of #[container] they are written
    Given a container that derives Clone and Debug <placement> #[container]
    When the container is instantiated
    Then a clone of the container should share its singletons
    And its Debug output should start with "<container> {"

    Examples:
      | placement | container              |
      | before    | DerivedBeforeContainer |
      | after     | DerivedAfterContainer  |

  @v0_1_0 @regression
  Scenario: The container keeps the visibility it was declared with
    Given an invalid container fixture "private_container"
    When the fixture is compiled
    Then compilation should fail with "struct `HiddenContainer` is private"

  @v0_3_0 @regression
  Scenario: A library that warns on missing docs gets none for the constructors, getters, dispatched types and providers snapfit writes
    Given a container fixture "documented_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_1_0 @regression
  Scenario Outline: Fields snapfit cannot generate code for are refused with a clear error
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture

    Examples:
      | fixture                        | line | expected_error                                                                                      |
      | conditional_field              | 10   | field 'metrics' cannot use #[cfg] or #[cfg_attr]; conditional dependencies are not supported        |
      | conditional_field_raw_cfg      | 10   | field 'metrics' cannot use #[cfg] or #[cfg_attr]; conditional dependencies are not supported        |
      | conditional_field_raw_cfg_attr | 10   | field 'metrics' cannot use #[cfg] or #[cfg_attr]; conditional dependencies are not supported        |
      | invalid_constructor_name       | 12   | constructor 'connect()' on field 'db' must be a function name, such as build = constructor(connect) |
      | quoted_constructor_name        | 8    | constructor "connect" on field 'db' must be written without quotes: build = constructor(connect)    |

  @v0_1_0 @regression
  Scenario: A trait-object field outside an Arc, without a factory, is told to build it in one
    Given an invalid container fixture "trait_object_named_cache"
    When the fixture is compiled
    Then compilation should fail with "field 'cache' has a trait-object type, which has no constructor; add build = factory to the field and build it in the build_cache method of the container's factories trait"
    And the compiler output should not mention "builder ="
    And the error should point at line 7 of the fixture

  @v0_2_0
  Scenario: An Arc of a trait object without an implementation or a factory is told to name one or the other
    Given an invalid container fixture "trait_object_without_factory"
    When the fixture is compiled
    Then compilation should fail with "field 'store' has a trait-object type, which has no constructor; name the type the container builds, such as implementation = StripeGateway, or add build = factory to the field and build it in the build_store method of the container's factories trait"
    And the compiler output should not mention "builder ="
    And the error should point at line 8 of the fixture

  @v0_3_0
  Scenario Outline: A type that has the trait object as its own type argument, inside the field's Arc, is told to build it in a factory
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "field 'archive' has a trait-object type, which has no constructor; add build = factory to the field and build it in the build_archive method of the container's factories trait"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                | line |
      | trait_object_inside_arc                | 10   |
      | trait_object_inside_arc_passed_as_type | 12   |

  @v0_1_0 @regression
  Scenario Outline: Graph errors point at the declaration that caused them
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error should point at line <line> of the fixture

    Examples:
      | fixture            | line |
      | unknown_dependency | 13   |
      | generic_container  | 4    |
      | dependency_cycle   | 9    |
