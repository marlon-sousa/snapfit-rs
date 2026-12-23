Feature: Refusing a field with several lifecycle attributes beside their problems

  As a Rust developer who gave a field two lifecycle attributes and made mistakes in them
  I want snapfit to refuse the second lifecycle and still report each attribute's problems
  So that one compile shows me everything to fix

  @v0_5_0
  Scenario: A field with the same lifecycle attribute twice is told to keep one
    Given an invalid container fixture "repeated_lifecycle"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has #[singleton] more than once; keep one"
    And the error should point at line 8 of the fixture
    And the compiler should report 1 errors

  @v0_5_0 @regression
  Scenario: Each lifecycle attribute's problems are reported beside the refusal of several lifecycles
    Given an invalid container fixture "several_lifecycles_with_problems"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has both #[singleton] and #[transient]; keep one"
    And compilation should fail with "field 'config': the setting 'build' is written more than once; keep one"
    And compilation should fail with "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 9 of the fixture should say "field 'config': the setting 'build' is written more than once; keep one"
    And the error at line 10 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: The same mistake in two lifecycle attributes is reported at each of them
    Given an invalid container fixture "several_lifecycles_with_the_same_mistake"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has both #[singleton] and #[transient]; keep one"
    And the error at line 9 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 10 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: The same mistake in two lifecycle attributes written by a macro is reported at each of them
    Given an invalid container fixture "several_lifecycles_through_a_macro"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has both #[singleton] and #[transient]; keep one"
    And the error at line 18 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 19 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: The same mistake in two lifecycle attributes written from one pattern of a macro shows once
    # Both attributes point at the same tokens of the macro, so the compiler merges the two identical errors.
    Given an invalid container fixture "several_lifecycles_from_one_macro_pattern"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has #[singleton] more than once; keep one"
    And the error at line 11 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: The rules of a field's declaration wait until it declares one lifecycle
    Given an invalid container fixture "several_lifecycles_before_declaration_rules"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has both #[singleton] and #[transient]; keep one"
    And the error at line 10 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the compiler output should not mention "is a singleton"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: A setting's mistake in two lifecycle attributes from one pattern of a macro shows at each setting
    # Each repeated setting comes from its own tokens of the call, so the two errors are not merged.
    Given an invalid container fixture "several_lifecycles_from_one_macro_pattern_with_settings"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has #[singleton] more than once; keep one"
    And the error at line 17 of the fixture should say "field 'config': the setting 'build' is written more than once; keep one"
    And the compiler should report 3 errors
