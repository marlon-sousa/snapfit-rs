Feature: Building transients that can fail

  As a Rust developer whose short-lived values open a session or read a file each time they are made
  I want to mark a transient whose constructor, builder or factory returns a Result as fallible
  So that each value I ask for hands me its failure, naming the field it came from, while the container itself is still built by new

  @v0_4_0
  Scenario: A fallible transient's try_get hands out a new value on every call
    Given the console, whose session can fail, is built by new
    When two sessions are asked for while the vault is open
    Then both sessions should be opened from the console's vault, one after the other

  @v0_4_0
  Scenario: A fallible transient's try_get returns its error, naming the field and the container
    Given the console, whose session can fail, is built by new
    And the vault is locked
    When a session is asked for
    Then the transient's error should say that snapfit could not build the field session of Console
    And its source should be the session's own error, saying that the vault is locked

  @v0_4_0
  Scenario: A transient built from a value that can fail, further down, is built when nothing fails
    Given the console, whose session can fail, is built by new
    When a summary, built from a report built from a session, is asked for
    Then the summary should hold a report built from a session opened from the console's vault
    And the vault should have recorded the session, then the report, then the summary

  @v0_4_0
  Scenario: A transient built from a value that can fail stops at the first failure
    Given the console, whose session can fail, is built by new
    And the vault is locked
    When a summary, built from a report built from a session, is asked for
    Then the transient's error should say that snapfit could not build the field session of Console
    And the vault should have recorded nothing

  @v0_4_0
  Scenario: A fallible factory receives the fresh values it needs already built
    Given the console, whose session can fail, is built by new
    When a transcript, built by a factory from a session, is asked for
    Then the transcript should hold the session its factory received, opened from the console's vault

  @v0_4_0
  Scenario: A factory is not called when a fresh value it needs fails
    Given the console, whose session can fail, is built by new
    And the vault is locked
    When a transcript, built by a factory from a session, is asked for
    Then the transient's error should say that snapfit could not build the field session of Console
    And the vault should have recorded nothing

  @v0_4_0
  Scenario: A fallible factory's own error names its field
    Given the console, whose session can fail, is built by new
    And the archive is full
    When a transcript, built by a factory from a session, is asked for
    Then the transient's error should say that snapfit could not build the field transcript of Console
    And its source should be the factory's own error, saying that the archive is full
    And the vault should have recorded the session, then the factory's call

  @v0_4_0
  Scenario: The field's own error is taken back from the error by downcast, by value
    Given the console, whose session can fail, is built by new
    And the vault is locked
    When a session is asked for
    Then downcasting the error to the archive's error should give the error back, still naming the field session of Console
    And downcasting it to the session's own error should give the vault's lock back

  @v0_4_0
  Scenario Outline: A fallible transient is refused where a singleton would be, and has no get getter
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture
    And the compiler should report <errors> errors

    Examples:
      | fixture                     | line | errors | expected_error |
      | fallible_default_transient  | 9    | 1      | field 'session' is fallible, and build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result |
      | fallible_leaf_build_transient | 14 | 1      | field 'session' is fallible, and the container's leaf_build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result |
      | fallible_transient_get      | 21   | 1      | no method named `get_session` found for reference `&Console` |
