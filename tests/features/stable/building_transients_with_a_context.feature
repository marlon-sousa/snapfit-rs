Feature: Building transients with the context their caller passes

  As a Rust developer whose short-lived values depend on what the caller knows when it asks, such as the request being served
  I want a transient to declare the type of that context, and its getter to take it
  So that every value is built from the caller's own context, passed on to the dependencies that take the same one

  @v0_4_0
  Scenario: A factory reads the borrowed context its getter is given, and the caller keeps it
    When the report desk is opened
    And the filter is got for the request of customer "Ada" for month 3
    Then the filter should keep the rows of customer "Ada"
    And the request should still be the caller's own, for month 3

  @v0_4_0
  Scenario: One borrowed context is passed to two getters
    When the report desk is opened
    Then the filter and the page got with one request of customer "Ada" for month 3 should both be built from it

  @v0_4_0
  Scenario: A transient built by new passes its borrowed context on to its dependencies that take the same one
    When the report desk is opened
    And the report is got for the request of customer "Grace" for month 7
    Then the report should be built by its own new from the desk's config
    And its filter should keep the rows of customer "Grace" and its page should show month 7

  @v0_4_0
  Scenario: A leaf whose getter takes a context it does not use is built by its own new
    When the report desk is opened
    Then the stamp got for a request should be built by the stamp's own new

  @v0_4_0
  Scenario: A context borrowed for 'static reaches a factory whose inputs have no lifetime
    When the report desk is opened
    Then the tax got for the region "EU" should be built for that region

  @v0_4_0
  Scenario: A factory consumes the owned context its getter is given
    When the search desk is opened
    And the matcher is got for the query "red shoes"
    Then the matcher should hold the query "red shoes" itself, not a clone

  @v0_4_0
  Scenario: An owned context is cloned for each dependency that takes it but the last, which takes it itself
    When the search desk is opened
    And the search is got for the query "red shoes"
    Then its matcher should hold a clone of the query "red shoes", made from the caller's own
    And its ranking should hold the query itself

  @v0_4_0
  Scenario: A callback borrowed as a trait object reaches factories and is passed on by a transient built by new
    When the greeting desk is opened
    Then the welcome got with a callback that writes names in capitals should greet with "Hello, ADA!" and show the banner "Welcome aboard, ADA"

  @v0_4_0
  Scenario: A boxed callback whose argument takes any lifetime reaches a factory
    When the greeting desk is opened
    Then the farewell got with a boxed callback that writes names in capitals should read "Goodbye, ADA."

  @v0_4_0
  Scenario: A transient whose factory can fail is tried with the context it is given
    When the greeting desk is opened
    Then trying to get the signature with a callback that writes names in capitals should give "ADA"
    And trying to get the signature with a callback that writes nothing should fail with the factory's own error

  @v0_4_0
  Scenario: A transient built by new that passes its context to one that can fail is tried with that context
    When the greeting desk is opened
    Then trying to get the letter with a callback that writes names in capitals should give one signed "ADA"
    And trying to get the letter with a callback that writes nothing should fail with its signature factory's own error

  @v0_4_0 @regression
  Scenario: A borrowed callback that binds its own 'a reaches a factory
    When the greeting desk is opened
    Then the toast got with a callback that binds its own lifetime and writes names in capitals should read "To ADA!"

  @v0_4_0 @regression
  Scenario: A borrowed callback that binds its own raw 'r#a reaches a factory
    When the greeting desk is opened
    Then the toast got with a callback that binds its own raw lifetime and writes names in capitals should read "Cheers, ADA!"

  @v0_4_0
  Scenario Outline: A context that a macro_rules! passes as a type is the same type as one written by hand
    When the desk that a macro_rules! writes with the context type it is passed as "<written>" is opened
    Then its summary should pass the request on to its filter, which keeps the rows of customer "Ada"

    Examples:
      | written                     |
      | the summary's context alone |
      | both contexts               |

  @v0_4_0
  Scenario Outline: A context written in a way snapfit cannot read is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 15 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                   | expected_error |
      | bare_context              | field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest |
      | quoted_context            | field 'report': context takes a type, not a string; write it unquoted: context = &ReportRequest |
      | parenthesised_context     | field 'report': 'context(&ReportRequest)' writes its type in parentheses; write it after an equals sign: context = &ReportRequest |
      | context_not_a_type        | field 'report': '3' is not a type the container can name; write the type in full, such as context = &ReportRequest |
      | context_inferred          | field 'report': 'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest |
      | context_with_a_type_macro | field 'report': '&Vec<request_type!()>' is written with the type macro 'request_type!', and snapfit cannot check the references, lifetimes or Self it writes; write the type itself, such as context = &ReportRequest |
      | repeated_context          | field 'report': context is given more than once; give the field one context |

  @v0_4_0 @regression
  Scenario Outline: A context whose type syn cannot read inside a group is refused beside the field's other problems
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "field 'report': '<written>' is not a type the container can name; write the type in full, such as context = &ReportRequest"
    And compilation should fail with "field 'report': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error should point at line 15 of the fixture
    And the compiler should report 2 errors
    And the compiler output should not mention "unexpected token"

    Examples:
      | fixture                       | written                                   |
      | context_malformed_type        | (a b)                                     |
      | context_malformed_nested_type | std::collections::HashMap<u8, Vec<(a b)>> |

  @v0_4_0
  Scenario Outline: A context snapfit cannot follow is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 15 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                       | expected_error |
      | context_on_singleton          | field 'report' is a singleton, built once with no caller to pass it a context; remove context, or mark the field #[transient] to build it for each caller |
      | exclusive_context             | field 'report' takes the context '&mut Address', a &mut reference, which can be neither shared among its dependencies nor cloned for them; borrow it with &, such as context = &Address, or take it owned |
      | context_with_a_named_lifetime | field 'report' takes the context '&'a Address', which holds a lifetime snapfit cannot declare, 'a; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &Address |
      | context_with_inner_lifetimes  | field 'report' takes the context '(&ReportRequest, &'_ ReportRequest)', which holds lifetimes snapfit cannot declare, the lifetime left out of an inner reference and '_; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &ReportRequest |
      | context_naming_self           | field 'report' takes the context 'Vec<Self>', which names Self, the container in its getter but another type in its provider and its factory's inputs; name the type itself |

  @v0_5_0
  Scenario: A context in parentheses is refused as the type inside them is, quoted as written
    Given an invalid container fixture "exclusive_context_in_parentheses"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "field 'report' takes the context '(&mut Address)', a &mut reference, which can be neither shared among its dependencies nor cloned for them"
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: A factory transient with a context cannot also list a dependency named context
    Given an invalid container fixture "factory_dependency_named_context"
    When the fixture is compiled
    Then compilation should fail with "field 'report' is built by a factory whose inputs hold its context in a field named context, and it also lists a dependency named context; rename that dependency's field, or build 'report' another way"
    And the error should point at line 21 of the fixture
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: Every problem of a context is reported with the other problems of its container
    Given an invalid container fixture "several_context_problems"
    When the fixture is compiled
    Then compilation should fail with "field 'settings' is a singleton, built once with no caller to pass it a context; remove context, or mark the field #[transient] to build it for each caller"
    And compilation should fail with "field 'settings' takes the context '&mut Self', a &mut reference"
    And compilation should fail with "field 'settings' takes the context '&mut Self', which names Self"
    And compilation should fail with "field 'report' takes the context '&'a ReportRequest', which holds a lifetime snapfit cannot declare"
    And compilation should fail with "field 'report' is built with build = default, which takes no dependencies"
    And the error should point at line 19 of the fixture
    And the error should point at line 22 of the fixture
    And the compiler should report 5 errors

  @v0_4_0
  Scenario: An owned context passed on to two dependencies must be Clone, which rustc reports at the dependent's context
    Given an invalid container fixture "context_not_clone"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `ReportRequest: Clone` is not satisfied"
    And the error should point at line 25 of the fixture
    # The getter and the provider's get clone it alike; rustc 1.97 reports it
    # once, or twice with incremental compilation on, which the gate turns off.
    And the compiler should report 1 errors

  @v0_4_0
  Scenario: A library that warns on missing docs gets no warning for what a context adds to the generated code
    Given a container fixture "context_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_4_0
  Scenario Outline: A lifetime snapfit cannot see is rustc's own error
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                        | line | expected_error |
      | context_with_a_hidden_lifetime                 | 11   | missing lifetime specifier |
      | value_borrowing_a_borrowed_context             | 14   | lifetime may not live long enough |
      | value_with_an_undeclared_lifetime              | 15   | use of undeclared lifetime name `'a` |
      | value_with_a_lifetime_beside_an_owned_context  | 14   | missing lifetime specifier |

  @v0_5_0 @regression
  Scenario Outline: A factory returns an impl Trait that keeps the borrowed context it is given, in editions 2021 and 2024
    Given a container fixture "impl_trait_transients_keeping_their_context" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then clippy should report no warning

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0 @regression
  Scenario Outline: An impl Trait read after the context, the container or the provider it borrows is gone is refused where each goes, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_outliving_its_context" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 23 of the fixture should say "cannot move out of `guest` because it is borrowed"
    And the error at line 29 of the fixture should say "cannot move out of `desk` because it is borrowed"
    And the error at line 36 of the fixture should say "cannot move out of `provider` because it is borrowed"
    And the compiler output should mention "impl Display + use<>"
    And the compiler should report 3 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0 @regression
  Scenario Outline: An impl Trait that is also 'static outlives the context, the container and the provider, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_keeping_nothing" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then clippy should report no warning

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0 @regression
  Scenario Outline: An impl Trait borrows its context even when its factory returns a type that does not, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_its_factory_refines" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 25 of the fixture should say "cannot move out of `guest` because it is borrowed"
    And the error at line 26 of the fixture should say "cannot move out of `desk` because it is borrowed"
    And the compiler should report 2 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario: An impl Trait from a factory with no borrowed context outlives the container in edition 2021
    Given a container fixture "impl_trait_transients_with_no_borrowed_context" for clippy
    When the fixture is linted with clippy in edition 2021
    Then clippy should report no warning

  @v0_5_0
  Scenario: An impl Trait from a factory with no borrowed context borrows the container in edition 2024
    Given a container fixture "impl_trait_transients_with_no_borrowed_context" for clippy
    When the fixture is linted with clippy in edition 2024
    Then the error at line 37 of the fixture should say "cannot move out of `desk` because it is borrowed"
    And the error at line 43 of the fixture should say "cannot move out of `desk` because it is borrowed"
    And the error at line 49 of the fixture should say "cannot move out of `desk` because it is borrowed"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: An impl Trait a type macro writes is refused with a borrowed context in edition 2021, even when it is 'static
    Given a container fixture "impl_trait_transient_through_a_type_macro" for clippy
    When the fixture is linted with clippy in edition 2021
    Then compilation should fail with "captures lifetime that does not appear in bounds"
    And the error should point at line 24 of the fixture
    And the error should point at line 27 of the fixture
    And the error should point at line 21 of the fixture
    And the compiler should report 8 errors

  @v0_5_0
  Scenario: An impl Trait a type macro writes keeps the borrowed context in edition 2024
    Given a container fixture "impl_trait_transient_through_a_type_macro" for clippy
    When the fixture is linted with clippy in edition 2024
    Then clippy should report no warning

  @v0_5_0 @regression
  Scenario Outline: The use<> rustc suggests for an impl Trait goes at the end of its type, in editions 2021 and 2024
    Given a container fixture "impl_trait_transients_of_several_words_outliving_their_context" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the compiler output should mention "impl std::fmt::Display + use<>"
    And the compiler output should mention "impl Iterator<Item = u8> + use<>"
    And the compiler should report 2 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: An undeclared lifetime in an impl Trait a factory returns is reported at the field, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_of_an_undeclared_lifetime" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then compilation should fail with "use of undeclared lifetime name `'missing`"
    And the error should point at line 12 of the fixture

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: An undeclared lifetime called 'gen is reported as undeclared alone in edition 2021, which does not reserve the name
    Given a container fixture "<fixture>" for clippy
    When the fixture is linted with clippy in edition 2021
    Then compilation should fail with "use of undeclared lifetime name"
    And the error should point at line <line> of the fixture
    And the compiler should report 2 errors

    Examples:
      | fixture                                                      | line |
      | impl_trait_transient_of_a_lifetime_edition_2024_reserves     | 12   |
      | impl_trait_transient_of_a_reserved_lifetime_through_a_macro  | 25   |

  @v0_5_0
  Scenario Outline: The use<> rustc suggests for an impl Trait a factory returns is refused at the field, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_capturing_by_name" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 12 of the fixture should say "`impl Trait` must mention the `Self` type of the trait"

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: A misspelt trait in an impl Trait a factory returns is one error at the field, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_of_a_misspelt_trait" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then compilation should fail with "cannot find trait `Displya` in this scope"
    And the error should point at line 12 of the fixture
    And the compiler should report 1 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: An impl Trait inside the arguments of another is refused at its field, in editions 2021 and 2024
    Given a container fixture "impl_trait_inside_another" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 12 of the fixture should say "nested `impl Trait` is not allowed"
    And the compiler should report 3 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0
  Scenario Outline: An impl Trait written where rustc takes none is one error at its field, in editions 2021 and 2024
    Given a container fixture "impl_trait_where_rustc_takes_none" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 13 of the fixture should say "`impl Trait` is not allowed in the return type of `Fn` trait bounds"
    And the error at line 16 of the fixture should say "`impl Trait` is not allowed in `fn` pointer return types"
    And the error at line 19 of the fixture should say "`impl Trait` is not allowed in paths"
    And the error at line 22 of the fixture should say "`impl Trait` is not allowed in paths"
    And the error at line 25 of the fixture should say "`impl Trait` is not allowed in paths"
    And the error at line 28 of the fixture should say "`impl Trait` is not allowed in paths"
    And the compiler should report 6 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0 @regression
  Scenario Outline: A deprecated trait in an impl Trait a factory returns is one warning at the field, in editions 2021 and 2024
    Given a container fixture "impl_trait_transient_of_a_deprecated_trait" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then clippy should report one warning, at line 16, saying "use of deprecated trait `Shown`"

    Examples:
      | edition |
      | 2021    |
      | 2024    |

  @v0_5_0 @regression
  Scenario: An impl Trait of a trait whose name edition 2024 reserves keeps the borrowed context in edition 2021
    Given a container fixture "names_reserved_in_edition_2024" for clippy
    When the fixture is linted with clippy in edition 2021
    Then clippy should report no warning

  @v0_5_0
  Scenario Outline: An impl Trait bound to the container's borrow, or behind a 'static reference, is refused at its field or at the container, in editions 2021 and 2024
    Given a container fixture "impl_trait_transients_borrowed_for_another_lifetime" for clippy
    When the fixture is linted with clippy in edition <edition>
    Then the error at line 12 of the fixture should say "lifetime may not live long enough"
    And the error at line 15 of the fixture should say "borrowed data escapes outside of method"
    And the error at line 9 of the fixture should say "lifetime may not live long enough"
    And the error at line 27 of the fixture should say "borrowed data escapes outside of method"
    And the compiler should report 7 errors

    Examples:
      | edition |
      | 2021    |
      | 2024    |
