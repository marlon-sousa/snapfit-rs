Feature: Refusing a repeated setting beside the container's other problems

  As a Rust developer who wrote a setting twice and made other mistakes too
  I want snapfit to refuse the repeat and still report every other problem
  So that one compile shows me everything to fix

  @v0_5_0 @regression
  Scenario: A setting written twice on the container or a field is refused beside an unknown dependency
    Given an invalid container fixture "repeated_settings_beside_other_problems"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 11 of the fixture should say "field 'config': the setting 'build' is written more than once; keep one"
    And the error at line 13 of the fixture should say "unknown dependency 'confog' on field 'db'"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: A setting of 0.5.0 written twice is refused beside an unknown dependency
    Given an invalid container fixture "repeated_container_settings_beside_other_problems"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "the setting 'concurrent_build' is written more than once; keep one"
    And the error at line 12 of the fixture should say "the setting 'fallible' is written more than once; keep one"
    And the error at line 17 of the fixture should say "unknown dependency 'confog' on field 'db'"
    And the compiler should report 3 errors
