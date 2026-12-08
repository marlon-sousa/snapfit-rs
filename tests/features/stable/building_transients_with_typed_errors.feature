Feature: Building transients that name their errors

  As a Rust developer who turns each failure into words of my own, such as "The server refused the password"
  I want a fallible transient to name its error type, so that its getter returns an enum of the fields that can fail
  So that I match on what failed, and a dependency that can fail, added later, stops my match from compiling until I handle it

  @v0_4_0
  Scenario: A transient naming its error returns it in a variant named after the field
    Given the terminal, whose session names the error it fails with, is built by new
    And the server refuses the password
    When a session is asked for from the terminal
    Then the error should be the session variant, holding the session's own error
    And the session's own error should say "The server refused the password"

  @v0_4_0
  Scenario: A transient's provider returns the same enum as its getter
    Given the terminal, whose session names the error it fails with, is built by new
    And the server refuses the password
    When a session is asked for from the session's provider
    Then the error should be the session variant, holding the session's own error

  @v0_4_0
  Scenario: A container a macro declares reads the error type the macro passes on as loose tokens
    When a session is asked for from a container a macro declared, passing the error type as loose tokens, whose server refuses the password
    Then the macro's container's error should be the session variant, holding the session's own error

  @v0_4_0
  Scenario: A transient that cannot fail, built from one that names its error, returns that error
    Given the terminal, whose session names the error it fails with, is built by new
    And the server refuses the password
    When a report, built from a session, is asked for from the terminal
    Then the report's error should be the session variant, holding the session's own error

  @v0_4_0
  Scenario: A transient built when nothing fails is handed out as it is
    Given the terminal, whose session names the error it fails with, is built by new
    When a report, built from a session, is asked for from the terminal
    Then the report should hold a session opened from the terminal's server

  @v0_4_0
  Scenario Outline: Each field of the chain that can fail has its own variant
    Given the terminal, whose session names the error it fails with, is built by new
    And <trouble>
    When an archive, built by a factory from a session, is asked for from the terminal
    Then the archive's error should be the <variant> variant, holding that field's own error, which says "<words>"

    Examples:
      | trouble                         | variant | words                           |
      | the server refuses the password | session | The server refused the password |
      | the server's archive is full    | archive | the archive is full             |

  @v0_4_0
  Scenario: The enum reads as snapfit's error, naming the field, with the field's own error as its source
    Given the terminal, whose session names the error it fails with, is built by new
    And the server's archive is full
    When an archive, built by a factory from a session, is asked for from the terminal
    Then the error should say that snapfit could not build the field archive of Terminal
    And its source should be the archive's own error

  @v0_4_0
  Scenario: The enum becomes snapfit's error with ?, naming the field, and its own error is taken back by downcast
    Given the terminal, whose session names the error it fails with, is built by new
    And the server's archive is full
    When an archive is asked for with ? in a function returning snapfit's error
    Then snapfit's error should name the field archive of Terminal
    And its source should be the archive's own error
    And the archive's own error should be taken back from it by downcast

  @v0_4_0
  Scenario Outline: A transient built from a field that names no error returns snapfit's error
    Given the terminal, whose session names the error it fails with, is built by new
    And <trouble>
    When a dashboard, built from a session and a monitor whose error is a String, is asked for from the terminal
    Then snapfit's error should name the field <field> of Terminal
    And its source should say "<words>"

    Examples:
      | trouble                         | field   | words                           |
      | the server refuses the password | session | The server refused the password |
      | the monitor is offline          | monitor | the monitor is offline          |

  @v0_4_0
  Scenario Outline: An error written in a way snapfit cannot read is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 13 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture             | expected_error |
      | bare_error          | field 'session': error needs a type; write the type of the error that building the field returns, such as error = OpenFailed |
      | quoted_error        | field 'session': error takes a type, not a string; write it unquoted: error = std::io::Error |
      | parenthesised_error | field 'session': 'error(std::io::Error)' writes its type in parentheses; write it after an equals sign: error = std::io::Error |
      | error_not_a_type    | field 'session': '3' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed |
      | error_inferred      | field 'session': 'impl std::error::Error' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed |
      | error_naming_self   | field 'session': 'Box<Self>' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed |
      | repeated_error      | field 'session': error is given more than once; give the field one error type |

  @v0_4_0 @regression
  Scenario: An error whose type syn cannot read inside a group is refused beside the field's other problems
    Given an invalid container fixture "error_malformed_type"
    When the fixture is compiled
    Then compilation should fail with "field 'session': '(a b)' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed"
    And compilation should fail with "field 'session': the setting 'deps' is written more than once; keep one"
    And the error should point at line 13 of the fixture
    And the compiler should report 2 errors
    And the compiler output should not mention "unexpected token"

  @v0_4_0
  Scenario Outline: An error snapfit cannot follow is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 13 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                            | expected_error |
      | error_without_fallible             | field 'session' names an error type but cannot fail; add fallible = true, or remove error |
      | error_field_without_a_variant_name | field 'self_' names an error type, so the error enums of the getters it can fail in hold a variant named after it in PascalCase, but its name in PascalCase is not an identifier, or is a keyword; rename the field |
      | error_on_singleton                 | error = <Type> on singleton dependency 'session' is planned for a future version of snapfit and is not implemented yet |

  @v0_4_0
  Scenario Outline: An error type that is not an Error is rustc's own error, at the type, however many enums hold it
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `<type>: std::error::Error` is not satisfied"
    And the error should point at line <line> of the fixture
    And the compiler should report <count> errors

    Examples:
      | fixture                         | type   | line | count |
      | error_type_not_an_error         | String | 21   | 1     |
      | error_type_without_error_impl   | Plain  | 24   | 4     |

  @v0_4_0
  Scenario: Every problem of an error is reported with the other problems of its container
    Given an invalid container fixture "several_error_problems"
    When the fixture is compiled
    Then compilation should fail with "error = <Type> on singleton dependency 'server' is planned for a future version of snapfit and is not implemented yet"
    And compilation should fail with "field 'session' names an error type but cannot fail; add fallible = true, or remove error"
    And compilation should fail with "field 'self_' names an error type, so the error enums of the getters it can fail in hold a variant named after it in PascalCase"
    And the error should point at line 22 of the fixture
    And the error should point at line 25 of the fixture
    And the error should point at line 28 of the fixture
    And the compiler should report 3 errors

  @v0_4_0
  Scenario: A library that warns on missing docs gets no warning for what an error adds to the generated code, even for an error type private to it
    Given a container fixture "typed_error_container" for clippy
    When the fixture is linted with clippy
    Then clippy should report no warning

  @v0_4_0
  Scenario: A dependency that can fail, added later, stops an exhaustive match on the enum from compiling until it is handled
    Given an invalid container fixture "typed_error_match_missing_a_variant"
    When the fixture is compiled
    Then compilation should fail with "non-exhaustive patterns: `Err(TerminalArchiveError::Session(_))` not covered"
    And the error should point at line 52 of the fixture
    And the compiler should report 1 errors

  @v0_4_0
  Scenario Outline: What builds a field that names its error must return that very error, which rustc reports at the fallible setting
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "mismatched types"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                 | line |
      | error_type_not_what_builds_returns                      | 24   |
      | error_type_not_what_builds_returns_beside_a_boxed_error | 35   |

  @v0_4_0
  Scenario: A field that names its error but whose builder returns a plain value is told to return a Result, at its fallible setting
    Given an invalid container fixture "error_named_beside_a_plain_value"
    When the fixture is compiled
    Then compilation should fail with "the field is marked `fallible = true`, so what builds it must return a `Result`, not `Session`"
    And the error should point at line 24 of the fixture
    And the compiler should report 1 errors
