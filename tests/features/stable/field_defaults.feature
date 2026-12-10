Feature: Saying once how a container's fields are built

  As a Rust developer whose fields are nearly all async, or nearly all fallible
  I want to say so once, in the container's field_defaults, and let a field say otherwise
  So that I do not repeat async = true or fallible = true on every field, and nothing is skipped silently

  @v0_5_0
  Scenario: A container's fields can fail by default, and a field that says fallible = false cannot
    When the pantry whose fields can fail by default is opened
    Then its shelf should be built by Default, its ledger opened by leaf_build's open, and its stock built from both
    And an order taken from it should come from its stock

  @v0_5_0
  Scenario: A leaf that can fail by default is built by the constructor leaf_build names, whose error the container returns
    When the cellar whose ledger fails to open, by the leaf_build its field defaults name, is opened
    Then the error should say that snapfit could not build the field ledger of Cellar, because it is too damp

  @v0_5_0
  Scenario: A container's fields are awaited by default, a leaf by the constructor leaf_build names, and a field that says async = false is built at once
    When the kitchen whose fields are async by default is opened
    Then its oven should be heated by leaf_build's awaited heat, and its stove built from the oven and the recipe book built at once

  @v0_5_0
  Scenario: A field that Default would build, but that its own setting or a default makes async or fallible, is refused at the field in one wording
    Given an invalid container fixture "field_default_cannot_be_followed"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "field 'region' is async, from the container's field_defaults, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error at line 12 of the fixture should say "field 'region' is fallible, from the container's field_defaults, and build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result"
    And the error at line 21 of the fixture should say "field 'region' is async, from the container's field_defaults, and the container's leaf_build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error at line 30 of the fixture should say "field 'region' is async, and the container's leaf_build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error at line 36 of the fixture should say "field 'region' is async, and build = default cannot build an async field, because Default::default() cannot be awaited; a field built by Default can say async = false, and an async field can be built by a constructor, a factory or a builder that is awaited"
    And the error at line 36 of the fixture should say "field 'region' is fallible, from the container's field_defaults, and build = default cannot build a fallible field, because Default::default() cannot fail; a field built by Default can say fallible = false, and a fallible field can be built by a constructor, a factory or a builder that returns a Result"
    And the compiler should report 6 errors

  @v0_5_0
  Scenario: An empty field_defaults sets no default and is refused at field_defaults
    Given an invalid container fixture "field_defaults_empty"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "field_defaults() is empty, so it sets no default; a container can leave field_defaults out, or name a default in it, such as field_defaults(async = true)"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: Each problem of a field_defaults is refused at the setting inside it, together with the others
    Given an invalid container fixture "field_defaults_unreadable"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "async in field_defaults needs a value; write async = true to have the container await what builds each field that does not say, or leave async out"
    And the error at line 11 of the fixture should say "fallible takes true or false, not 1; write fallible = true, or fallible = false"
    And the error at line 12 of the fixture should say "Unknown field: `bogus`. Available values: `async`, `fallible`, `leaf_build`"
    And the error at line 13 of the fixture should say "the setting 'async' is written more than once; keep one"
    And the error at line 14 of the fixture should say "leaf_build = factory cannot build the container's fields that have no deps"
    And the error at line 22 of the fixture should say "field_defaults takes its settings in parentheses, not after '=', such as field_defaults(async = true)"
    And the error at line 28 of the fixture should say "field_defaults takes its settings in parentheses, not in square brackets or braces, such as field_defaults(async = true)"
    And the error at line 34 of the fixture should say "field_defaults takes its settings in parentheses, not in square brackets or braces, such as field_defaults(async = true)"
    And the compiler should report 8 errors

  @v0_5_0
  Scenario Outline: A setting the container no longer knows, leaf_build as written until 0.4.0 or the once unstable mode, is refused once, however it is written
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "Unknown field: `<setting>`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                | setting    | line |
      | leaf_build_on_the_container                            | leaf_build | 13   |
      | mode_on_the_container                                  | mode       | 7    |
      | mode_written_twice_on_the_container                    | mode       | 7    |
      | leaf_build_on_the_container_beside_field_defaults      | leaf_build | 8    |
      | leaf_build_on_the_container_as_tokens_through_a_macro  | leaf_build | 10   |
      | leaf_build_on_the_container_as_an_expr_through_a_macro | leaf_build | 10   |

  @v0_5_0 @regression
  Scenario Outline: Both settings the container no longer knows, written together, are refused one error each
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "Unknown field: `mode`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`"
    And the error at line <line> of the fixture should say "Unknown field: `leaf_build`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`"
    And the compiler output should not mention "Multiple errors"
    And the compiler should report 2 errors

    Examples:
      | fixture                                                       | line |
      | mode_and_leaf_build_on_the_container                          | 8    |
      | mode_written_twice_beside_leaf_build_on_the_container         | 8    |
      | mode_and_leaf_build_on_the_container_through_a_macro          | 10   |
      | mode_and_leaf_build_on_the_container_as_meta_fragments        | 8    |
      | mode_and_leaf_build_on_the_container_written_raw              | 8    |
      | mode_written_raw_and_plain_beside_leaf_build_on_the_container | 8    |

  @v0_5_0 @regression
  Scenario: Settings field_defaults does not know and settings the container does not know are refused one error each
    Given an invalid container fixture "unknown_settings_in_field_defaults_and_on_the_container"
    When the fixture is compiled
    Then the error at line 6 of the fixture should say "Unknown field: `mode`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`"
    And the error at line 6 of the fixture should say "Unknown field: `leaf_build`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`"
    And the error at line 5 of the fixture should say "Unknown field: `bogus`. Available values: `async`, `fallible`, `leaf_build`"
    And the error at line 5 of the fixture should say "Unknown field: `other`. Available values: `async`, `fallible`, `leaf_build`"
    And the compiler should report 4 errors

  @v0_5_0
  Scenario: A transient that names its error is fallible by a default fallible = true, and returns that error
    When a session is opened from the console whose fields can fail by default and whose session names its error
    Then the session's getter should return the session's own error type

  @v0_5_0
  Scenario: A transient that names its error but is not fallible, by its own setting or by default, is refused saying which
    Given an invalid container fixture "error_without_fallible_under_field_defaults"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "field 'session' names an error type but says fallible = false, so it cannot fail; a field that names its error can fail by saying fallible = true, or by leaving fallible out when the container's field_defaults say fallible = true"
    And the error at line 19 of the fixture should say "field 'session' names an error type but cannot fail, since the container's field_defaults say fallible = false; a field that names its error can fail by saying fallible = true"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: What builds a field async by default and is no future is rustc's own error, at the field's name
    Given an invalid container fixture "async_by_default_not_a_future"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "`Clock` is not a future"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: What builds a field fallible by default and returns no Result is refused at the field's name
    Given an invalid container fixture "fallible_by_default_not_a_result"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `Config`"
    And the error at line 29 of the fixture should say "the field is fallible, so what builds it must return a `Result`, not `Session`"
    And the compiler should report 2 errors
