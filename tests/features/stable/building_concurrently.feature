Feature: Building an async container's singletons concurrently

  As a Rust developer whose services connect to several slow systems when they start
  I want to say that my container builds its async singletons concurrently
  So that independent connections overlap while each waits, instead of adding up

  @v0_5_0
  Scenario: Building concurrently a container that has nothing async is refused at the setting
    Given an invalid container fixture "concurrent_build_with_nothing_async"
    When the fixture is compiled
    Then compilation should fail with "concurrent_build = true has nothing to build concurrently, because no field of 'App' is async"
    And the error should point at line 9 of the fixture
    And the compiler should report 1 errors

  @v0_5_0
  Scenario Outline: A concurrent_build that is not true or false is refused at the setting
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<message>"
    And the error should point at line 8 of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                         | message                                                                                                                    |
      | concurrent_build_bare           | the setting 'concurrent_build' needs a value, such as concurrent_build = true                                              |
      | concurrent_build_in_parentheses | concurrent_build takes its value after '=', not in parentheses; write concurrent_build = true, or concurrent_build = false |
      | concurrent_build_quoted         | concurrent_build takes true or false, not "true"; write concurrent_build = true, or concurrent_build = false               |
