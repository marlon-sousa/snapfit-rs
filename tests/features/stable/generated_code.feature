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

  @v0_5_0 @regression
  Scenario: A type written in parentheses, on a field or in a setting, is read as the type inside them
    Given a container fixture "types_in_parentheses" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_5_0
  Scenario: Parentheses a type does not need are reported by rustc once, where the user wrote them, and never at a list's entry spelt as an implementation already held
    Given a container fixture "unused_parentheses_around_types" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 72, saying "unnecessary parentheses around type"
    And clippy should warn at line 73, saying "unnecessary parentheses around type"
    And clippy should warn at line 75, saying "unnecessary parentheses around type"
    And clippy should warn at line 76, saying "unnecessary parentheses around type"
    And clippy should warn at line 77, saying "unnecessary parentheses around type"
    And clippy should warn at line 78, saying "unnecessary parentheses around type"
    And clippy should warn at line 81, saying "unnecessary parentheses around type"
    And clippy should warn at line 99, saying "unnecessary parentheses around type"
    And clippy should warn at line 100, saying "unnecessary parentheses around type"
    And clippy should warn at line 106, saying "unnecessary parentheses around type"
    And clippy should warn at line 108, saying "unnecessary parentheses around type"
    And clippy should warn at line 135, saying "unnecessary parentheses around type"
    And clippy should warn at line 141, saying "unnecessary parentheses around type"
    And clippy should report 13 warnings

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
  Scenario: Fields, deps entries, setters and the functions settings name can be called gen in edition 2021, which does not reserve it
    Given a container fixture "settings_naming_what_edition_2024_reserves" for clippy
    When the fixture is linted with clippy in edition 2021
    Then clippy should report no warning

  @v0_5_0
  Scenario: Fields a factory builds or receives, and a dispatched method and its argument, can be called gen in edition 2021
    Given a container fixture "gen_with_factories_and_static_dispatch" for clippy
    When the fixture is linted with clippy in edition 2021
    Then clippy should report no warning

  @v0_5_0
  Scenario Outline: A function and a setter called gen that do not exist are one error each, at the leaf and at the deps entry, in editions 2021 and 2024
    Given a container fixture "gen_named_where_there_is_none" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 26 of the fixture should say "named `r#gen` found for struct `Config` in the current scope"
    And the error at line 28 of the fixture should say "no method named `r#gen` found for struct `ReportBuilder` in the current scope"
    And the compiler should report 2 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: A leaf_build function and a deps entry can be written gen for an r#gen, in editions 2021 and 2024
    Given a container fixture "settings_naming_gen_without_its_raw_prefix" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then clippy should report no warning

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: A container with async fields, factories and builders compiles in a crate of edition 2021, as in one of edition 2024
    Given a container fixture "async_container_with_factories_and_builders" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then clippy should report no warning

    Examples:
      | edition |
      | 2021    |
      | 2024    |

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
  Scenario Outline: A deprecated container or field warns nowhere in what snapfit writes
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

    Examples:
      | fixture                                              |
      | deprecated_container                                 |
      | deprecated_container_with_transients_of_every_shape  |
      | deprecated_fields_of_every_shape                     |

  @v0_5_0 @regression
  Scenario Outline: A deprecated function named in the setting of a deprecated field or container still warns
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report one warning, at line <line>, saying "use of deprecated associated function `Config::read`: use Config::loaded"

    Examples:
      | fixture                                                | line |
      | deprecated_function_in_a_setting                       | 18   |
      | deprecated_function_in_a_deprecated_container_setting  | 20   |
      | deprecated_function_in_a_deprecated_transient_setting  | 16   |

  @v0_5_0 @regression
  Scenario Outline: A deprecated type warns nowhere when the field that names it, or its container, allows it
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

    Examples:
      | fixture                                          |
      | deprecated_types_allowed_on_their_fields         |
      | deprecated_types_allowed_on_the_container        |
      | deprecated_types_allowed_in_every_form           |
      | deprecated_types_allowed_beside_other_levels     |
      | deprecated_types_allowed_inside_other_types      |
      | deprecated_types_allowed_through_macro_fragments |

  @v0_5_0 @regression
  Scenario: A deprecated type one field allows still warns once at each field that does not
    Given a container fixture "deprecated_types_allowed_on_some_fields" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 86, saying "use of deprecated struct `Older`"
    And clippy should warn at line 91, saying "use of deprecated struct `Older`"
    And clippy should warn at line 103, saying "use of deprecated struct `Older`"
    And clippy should warn at line 120, saying "use of deprecated struct `Older`"
    And clippy should warn at line 125, saying "use of deprecated struct `Old`"
    And clippy should warn at line 145, saying "use of deprecated struct `Jammed`"
    And clippy should warn at line 152, saying "use of deprecated struct `Old`"
    And clippy should report 7 warnings

  @v0_5_0 @regression
  Scenario: A deprecated context that several fields share still warns once at each field that does not allow it
    Given a container fixture "deprecated_context_allowed_on_some_fields" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 26, saying "use of deprecated struct `Order`"
    And clippy should warn at line 28, saying "use of deprecated struct `Order`"
    And clippy should warn at line 45, saying "use of deprecated struct `Order`"
    And clippy should warn at line 47, saying "use of deprecated struct `Order`"
    And clippy should report 4 warnings

  @v0_5_0
  Scenario: A deprecated type named again in the same words warns where a value is built from it, and otherwise at its first naming
    Given a container fixture "deprecated_type_named_again_in_the_same_words" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 29, saying "use of deprecated struct `Old`"
    And clippy should warn at line 31, saying "use of deprecated struct `Old`"
    And clippy should warn at line 39, saying "use of deprecated struct `Old`"
    And clippy should report 3 warnings

  @v0_5_0
  Scenario: An expectation of deprecated that the struct never fulfils is reported by rustc, and by nothing else
    Given a container fixture "deprecated_expected_where_the_struct_never_names_it" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 31, saying "this lint expectation is unfulfilled"
    And clippy should warn at line 39, saying "this lint expectation is unfulfilled"
    And clippy should warn at line 43, saying "this lint expectation is unfulfilled"
    And clippy should report 3 warnings

  @v0_5_0
  Scenario: A crate that forbids deprecated and allows it on a transient is refused by rustc once, at that allow
    Given an invalid container fixture "forbidden_deprecated_type_allowed_on_a_transient"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A crate that forbids deprecated and expects it on its fields is refused by rustc at each expect
    Given an invalid container fixture "forbidden_deprecated_type_expected"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "expect(deprecated) incompatible with previous forbid"
    And the error at line 13 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 16 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A crate that forbids deprecated and allows it on a container is refused by rustc at each allow whose condition holds
    Given an invalid container fixture "forbidden_deprecated_type_allowed_on_a_container"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "expect(deprecated) incompatible with previous forbid"
    And the error at line 11 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 18 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 25 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the compiler should report 4 errors

  @v0_5_0
  Scenario: A type that does not implement the dispatched trait is reported once, also when the first field naming it allows a lint
    Given an invalid container fixture "unimplemented_dispatched_type_allowed_on_one_field"
    When the fixture is compiled
    Then the error at line 16 of the fixture should say "`Names` cannot dispatch the trait `Named`"
    And the error at line 19 of the fixture should say "the trait bound `Bad: Named` is not satisfied"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: An allow that names no lint is refused by rustc once, where the user wrote it
    Given an invalid container fixture "malformed_allows"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "malformed `allow` attribute input"
    And the error at line 13 of the fixture should say "malformed `allow` attribute input"
    And the error at line 18 of the fixture should say "malformed `allow` attribute input"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A dependency that allows a lint and is of another type is reported once for each dependent, at the function it is passed to
    Given an invalid container fixture "allowed_dependencies_of_another_type"
    When the fixture is compiled
    Then the error at line 30 of the fixture should say "mismatched types"
    And the error at line 41 of the fixture should say "mismatched types"
    And the compiler output should mention "first: Arc<First>"
    And the compiler output should mention "second: Arc<Second>"
    And the compiler output should mention "arguments to this function are incorrect"
    And the compiler should report 4 errors

  @v0_5_0 @regression
  Scenario: Refused containers that allow a deprecated type they dispatch report their mistakes alone
    Given an invalid container fixture "refused_containers_allowing_deprecated"
    When the fixture is compiled
    Then the error at line 30 of the fixture should say "has no setting 'bogus'"
    And the error at line 40 of the fixture should say "has no setting 'bogus'"
    And the error at line 48 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 53 of the fixture should say "#[container(introspection = true)] is planned for a future version"
    And the compiler should report 4 errors
    And the compiler output should not mention "use of deprecated"

  @v0_5_0 @regression
  Scenario Outline: The user's own use of a deprecated singleton or container still warns
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy
    Then clippy should report one warning, at line <line>, saying "<warning>"

    Examples:
      | fixture                                                 | line | warning                                                |
      | deprecated_singleton_read_by_the_user                   | 19   | use of deprecated field `Store::config`: use the cart  |
      | deprecated_container_used_by_the_user                   | 18   | use of deprecated struct `Shop`: use Store             |
      | deprecated_container_factories_implemented_by_the_user  | 13   | use of deprecated struct `Shop`: use Store             |

  @v0_5_0 @regression
  Scenario: Calling a getter of a deprecated singleton or transient warns with the field's note, once at each call
    Given a container fixture "deprecated_getters_called_by_the_user" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 148, saying "use of deprecated method `Store::get_config`: use the cart"
    And clippy should warn at line 149, saying "use of deprecated method `Store::get_cart`: use the basket"
    And clippy should warn at line 150, saying "use of deprecated method `Store::get_cart_provider`: use the basket"
    And clippy should warn at line 151, saying "use of deprecated method `Store::try_get_till`"
    And clippy should warn at line 152, saying "use of deprecated method `Store::get_till_provider`"
    And clippy should warn at line 153, saying "use of deprecated method `Store::get_drawer`: use the till"
    And clippy should warn at line 154, saying "use of deprecated method `Store::get_drawer_provider`: use the till"
    And clippy should warn at line 157, saying "use of deprecated method `Store::get_type`: use the kind"
    And clippy should warn at line 158, saying "use of deprecated method `Store::get_type_provider`: use the kind"
    And clippy should warn at line 159, saying "use of deprecated method `Store::get_basket`: use the cart"
    And clippy should warn at line 160, saying "use of deprecated method `Store::get_basket_provider`: use the cart"
    And clippy should warn at line 161, saying "use of deprecated method `Kiosk::get_config`: use the store"
    And clippy should warn at line 162, saying "use of deprecated method `Kiosk::get_cart`: use the store"
    And clippy should warn at line 163, saying "use of deprecated method `Kiosk::get_cart_provider`: use the store"
    And clippy should warn at line 164, saying "use of deprecated method `Stall::get_config`: use the kiosk"
    And clippy should warn at line 165, saying "use of deprecated method `Stall::get_cart`: use the shelf"
    And clippy should warn at line 166, saying "use of deprecated method `Booth::get_config`"
    And clippy should warn at line 167, saying "use of deprecated method `Booth::get_cart`: use the stall"
    And clippy should warn at line 168, saying "use of deprecated method `Booth::get_db`"
    And clippy should warn at line 169, saying "use of deprecated method `Booth::get_till`"
    And clippy should warn at line 170, saying "use of deprecated method `Booth::get_rack`: use the shelf"
    And clippy should warn at line 173, saying "use of deprecated method `Shop::get_till`: use the store's till"
    And clippy should warn at line 174, saying "use of deprecated method `Store::get_config`: use the cart"
    And clippy should warn at line 175, saying "use of deprecated method `Store::get_cart_provider`: use the basket"
    And clippy should report 24 warnings

  @v0_5_0
  Scenario: A singleton and a transient deprecated since what is no version are each reported by clippy once
    Given a container fixture "deprecated_since_no_version" for clippy
    When the fixture is linted with clippy
    Then clippy should warn at line 12, saying "the since field must contain a semver-compliant version"
    And clippy should warn at line 15, saying "the since field must contain a semver-compliant version"
    And clippy should report 2 warnings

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
      | forbidden_deprecated_transient          | 13   |
      | forbidden_deprecated_dispatched_method  | 9    |

  @v0_5_0
  Scenario: A container, a singleton and a transient marked deprecated twice are refused by rustc alone
    Given an invalid container fixture "repeated_deprecated_container"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "multiple `deprecated` attributes"
    And the error at line 15 of the fixture should say "multiple `deprecated` attributes"
    And the error at line 19 of the fixture should say "multiple `deprecated` attributes"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A singleton and a transient whose deprecated rustc cannot read are each refused once, at that deprecated
    Given an invalid container fixture "malformed_deprecated_fields"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "malformed `deprecated` attribute input"
    And the error at line 14 of the fixture should say "malformed `deprecated` attribute input"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: A singleton and a transient whose deprecated has a list rustc cannot read are each refused once
    Given an invalid container fixture "deprecated_fields_with_an_unreadable_list"
    When the fixture is compiled
    Then on rustc 1.97 or newer, the error at line 10 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 10 of the fixture should say "unknown meta item 'until'"
    And on rustc 1.97 or newer, the error at line 13 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 13 of the fixture should say "unknown meta item 'until'"
    And on rustc 1.97 or newer, the error at line 16 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 16 of the fixture should say "incorrect meta item"
    And on rustc 1.97 or newer, the error at line 19 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 19 of the fixture should say "incorrect meta item"
    And on rustc 1.97 or newer, the error at line 22 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 22 of the fixture should say "literal in `deprecated` value must be a string"
    And on rustc 1.97 or newer, the error at line 25 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 25 of the fixture should say "literal in `deprecated` value must be a string"
    And on rustc 1.97 or newer, the error at line 28 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 28 of the fixture should say "multiple 'note' items"
    And on rustc 1.97 or newer, the error at line 31 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 31 of the fixture should say "multiple 'note' items"
    And on rustc 1.97 or newer, the error at line 34 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 34 of the fixture should say "item in `deprecated` must be a key/value pair"
    And on rustc 1.97 or newer, the error at line 37 of the fixture should say "malformed `deprecated` attribute input"
    And on rustc older than 1.97, the error at line 37 of the fixture should say "item in `deprecated` must be a key/value pair"
    And the error at line 40 of the fixture should say "wrong meta list delimiters"
    And the error at line 43 of the fixture should say "wrong meta list delimiters"
    And the error at line 46 of the fixture should say "suggestions on deprecated items are unstable"
    And the error at line 49 of the fixture should say "suggestions on deprecated items are unstable"
    And the compiler should report 14 errors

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
  Scenario: A crate that forbids deprecated is told once at each deprecated singleton and transient
    Given an invalid container fixture "forbidden_deprecated_fields"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 16 of the fixture should say "allow(deprecated) incompatible with previous forbid"
    And the error at line 19 of the fixture should say "allow(deprecated) incompatible with previous forbid"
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
