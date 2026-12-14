Feature: Building a field with its type's builder

  As a Rust developer whose type is built through a builder, from a crate such as bon or typed-builder or written by hand
  I want the container to pass each dependency to the builder's setter of that name
  So that two dependencies of the same type can never take each other's place, and the compiler checks every name

  @v0_1_0 @regression
  Scenario: Labels pass two parts of the same trait to their own setters, whatever order deps lists them in
    When the site whose writer's builder takes memory_files as memory and folder_files as disk is instantiated
    Then the site writer should write to disk through folder_files and to memory through memory_files

  @v0_1_0
  Scenario: Each dependency without a label is passed to the setter of its own name
    When the shelves whose catalog's builder takes write_db and read_db by their own names are instantiated
    Then the catalog should read from the container's read_db and write to its write_db

  @v0_1_0
  Scenario: A hand-written builder names the functions its chain starts and finishes with
    When the reports whose report's hand-written builder starts with draft and finishes with publish are instantiated
    Then the report should be published with the container's config

  @v0_1_0
  Scenario Outline: A builder setting that cannot be followed is refused at its field
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture

    Examples:
      | fixture                 | line | expected_error |
      | label_without_builder   | 20   | the dependency 'disk = folder_files' of field 'site_reader' has a label, which names a builder setter; write folder_files alone, or build the field with build = builder |
      | duplicate_setter        | 20   | field 'site_writer' passes more than one dependency to the builder setter 'disk'; give each dependency its own setter |
      | invalid_builder_setting | 8    | builder(begin = make, finish = "done") on field 'exporter' cannot be read; builder takes start and finish, each with a function's name, such as builder(start = new_builder, finish = done) |
      | builder_trait_object    | 8    | field 'writer' has a trait-object type, which has no constructor; name the type the container builds, such as implementation = StripeGateway, or add build = factory to the field and build it in the build_writer method of the container's factories trait |

  @v0_1_0
  Scenario: A setter the builder does not have is the compiler's error at its label
    Given an invalid container fixture "builder_unknown_setter"
    When the fixture is compiled
    Then compilation should fail with "no method named `disc` found"
    And the error should point at line 22 of the fixture
    And the compiler output should mention "there is a method `disk` with a similar name"

  @v0_1_0 @regression
  Scenario Outline: A builder whose start takes an argument is the compiler's error at the start, with no edit suggested inside the attribute
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "this function takes 1 argument but 0 arguments were supplied"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors
    And on rustc 1.97 or newer, the compiler output should not mention "/* u32 */"

    Examples:
      | fixture                              | line |
      | builder_start_with_an_argument       | 32   |
      | builder_named_start_with_an_argument | 35   |

  @v0_1_0 @regression
  Scenario Outline: A method named after a word written for something else is the compiler's error at that word, with no edit suggested inside the attribute
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 32 of the fixture
    And the compiler should report 1 errors
    And on rustc 1.97 or newer, the compiler output should not mention "<edit>"

    Examples:
      | fixture                                                 | expected_error                                             | edit                |
      | builder_finish_with_an_argument                         | this method takes 1 argument but 0 arguments were supplied | /* u8 */            |
      | builder_entry_setter_with_two_arguments                 | this method takes 2 arguments but 1 argument was supplied  | /* u8 */            |
      | builder_entry_setter_named_otherwise                    | no method named `folder_files` found                       | with a similar name |
      | builder_without_its_default_finish                      | no method named `build` found                              | with a similar name |
      | builder_without_its_default_start                       | named `builder` found for struct `SiteWriter`              | with a similar name |
      | builder_raw_entry_setter_with_two_arguments             | this method takes 2 arguments but 1 argument was supplied  | /* u8 */            |
      | builder_raw_word_without_its_default_finish             | no method named `build` found                              | with a similar name |
      | builder_named_start_and_default_finish_with_an_argument | this method takes 1 argument but 0 arguments were supplied | /* u8 */            |
      | builder_named_finish_without_its_default_start          | named `builder` found for struct `SiteWriter`              | with a similar name |

  @v0_1_0
  Scenario Outline: A misspelt start or finish is the compiler's error at its name, with rustc's help naming the method meant
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line 32 of the fixture
    And the compiler output should mention "<help>"

    Examples:
      | fixture                 | expected_error                            | help                                                       |
      | builder_misspelt_finish | no method named `dome` found              | there is a method `done` with a similar name               |
      | builder_misspelt_start  | named `mak` found for struct `SiteWriter` | there is an associated function `make` with a similar name |

  @v0_1_0
  Scenario: A label and a finish whose methods take another number of arguments are each the compiler's error at its name
    Given an invalid container fixture "builder_label_and_finish_with_other_arguments"
    When the fixture is compiled
    Then compilation should fail with "this method takes 2 arguments but 1 argument was supplied"
    And the error at line 32 of the fixture should say "this method takes 1 argument but 0 arguments were supplied"
    And every error should point at line 32 of the fixture
    And the compiler should report 2 errors
    And the compiler output should mention "/* u8 */"
    And the compiler output should mention "/* u16 */"

  @v0_1_0 @regression
  Scenario Outline: Several borrowed names with another number of arguments are each the compiler's error at its word, with no edit suggested inside the attribute
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "this method takes 1 argument but 0 arguments were supplied"
    And every error should point at line <line> of the fixture
    And the compiler should report <errors> errors
    And on rustc 1.97 or newer, the compiler output should not mention "/* u"

    Examples:
      | fixture                                         | line | errors |
      | builder_entries_and_finish_with_other_arguments | 42   | 3      |
      | builder_through_a_macro_with_other_arguments    | 40   | 2      |

  @v0_1_0
  Scenario: A deprecated setter or finish named after a deps entry or the builder word is still reported as deprecated there
    Given an invalid container fixture "builder_deprecated_borrowed_names"
    When the fixture is compiled
    Then compilation should fail with "use of deprecated method `SiteWriterBuilder::folder_files`"
    And the error at line 36 of the fixture should say "use of deprecated method `SiteWriterBuilder::build`"
    And every error should point at line 36 of the fixture
    And the compiler should report 2 errors

  @v0_1_0 @regression
  Scenario: A field a typed-builder builder still needs is the compiler's error at the builder word, with no edit suggested inside the attribute
    Given an invalid container fixture "builder_typed_builder_missing_field"
    When the fixture is compiled
    Then compilation should fail with "this method takes 1 argument but 0 arguments were supplied"
    And the error should point at line 18 of the fixture
    And the compiler should report 1 errors
    And the compiler output should mention "Missing_required_field_memory_files"
    And on rustc 1.97 or newer, the compiler output should not mention "/* SiteWriterBuilder_Error"

  @v0_1_0
  Scenario Outline: A deps entry that names a field of the builder rather than a method is the compiler's error at the entry, with rustc's edit inside the attribute
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "no method named `folder_files` found for struct `SiteWriterBuilder`"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors
    And the compiler output should mention "<help>"

    Examples:
      | fixture                               | line | help                                       |
      | builder_entry_naming_a_function_field | 34   | surround the field access with parentheses |
      | builder_entry_naming_a_plain_field    | 30   | remove the arguments                       |

  @v0_1_0
  Scenario Outline: A setter, finish or start from a trait not in scope keeps rustc's help to import it, at the word it borrows
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors
    And the compiler output should mention "<help>"

    Examples:
      | fixture                                  | line | expected_error                                                      | help                                                                        |
      | builder_setter_from_a_trait_not_in_scope | 44   | no method named `folder_files` found for struct `SiteWriterBuilder` | trait `Files` which provides `folder_files` is implemented but not in scope |
      | builder_finish_from_a_trait_not_in_scope | 42   | no method named `build` found for struct `SiteWriterBuilder`        | trait `Finish` which provides `build` is implemented but not in scope       |
      | builder_start_from_a_trait_not_in_scope  | 40   | named `builder` found for struct `SiteWriter`                       | trait `Start` which provides `builder` is implemented but not in scope      |

  @v0_1_0
  Scenario: A setter a typestate builder needs and deps leaves out is a compile error
    Given an invalid container fixture "builder_missing_setter"
    When the fixture is compiled
    Then compilation should fail with "was not set"
    And the error should point at line 22 of the fixture
