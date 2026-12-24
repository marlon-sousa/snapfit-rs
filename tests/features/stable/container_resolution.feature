Feature: Container Dependency Resolution

  As a Rust developer building services with snapfit
  I want container-managed singletons to resolve topologically and invalid graphs to be rejected at compile time
  So that dependent components receive shared instances without domain pollution or runtime wiring errors

  @v0_1_0
  Scenario: Singletons are instantiated once and shared by reference
    Given an AppContainer with leaf Config, Database, and UserService
    When the container is instantiated
    Then the container should provide a Config singleton
    And the container should provide a Database singleton
    And the container should provide a UserService singleton
    And the Database singleton should reference the exact same Config instance as the container
    And the UserService singleton should reference the exact same Database instance as the container

  @v0_1_0
  Scenario: Multiple dependencies of the same type are distinguished by field name
    Given an AppContainer with "read_db" and "write_db" singletons of type Database
    When the container is instantiated
    Then the container should provide separate "read_db" and "write_db" instances
    And the "read_db" instance should have a different memory address from the "write_db" instance

  @v0_1_0
  Scenario: Values are built in declaration order, each after the fields it needs
    When the container declaring service, db, config and clock in that order is instantiated
    Then its values should be built in the order "config, db, service, clock"

  @v0_1_0
  Scenario: A field holds the concrete type a constructor takes as a trait object
    When the container whose payments field holds the concrete StripeGateway is instantiated
    Then the checkout service, whose constructor takes the PaymentGateway trait object, should charge through that same gateway

  @v0_1_0
  Scenario Outline: Invalid container declarations are refused at compile time with actionable diagnostics
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And the error should point at line <line> of the fixture

    Examples:
      | fixture                    | line | expected_error                                                                                                                     |
      | unknown_dependency         | 13   | unknown dependency 'confog' on field 'db'. You must choose between the dependencies the container can wire: [config, user_service] |
      | dependency_cycle           | 9    | dependency cycle: service_a depends on service_b, which depends on service_a                                                       |
      | self_dependency_cycle      | 8    | dependency cycle: service_a depends on itself                                                                                      |
      | conflicting_lifecycle      | 8    | field 'config' has both #[singleton] and #[transient]; keep one                                                                    |
      | tuple_struct_container     | 7    | tuple structs are not supported by #[container]; use named fields                                                                  |
      | second_container_attribute | 8    | multiple #[container] attributes are not allowed                                                                                   |

  @v0_5_0 @regression
  Scenario: A struct with several #[container] attributes is refused once for them, beside the problems of their settings and of its fields
    Given an invalid container fixture "container_attributes_written_again"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 18 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 26 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 30 of the fixture should say "field 'plain' has no snapfit attribute"
    And the error at line 45 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 51 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 58 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 65 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 72 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 79 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 90 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 87 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 88 of the fixture should say "concurrent_build takes true or false, not maybe"
    And the error at line 91 of the fixture should say "field 'config': #[singleton] has no setting 'oops'"
    And the error at line 101 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 108 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 106 of the fixture should say "crate takes the path snapfit is reached through, not a string; write it unquoted: crate = di"
    And the error at line 115 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 123 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 120 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 121 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 122 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 130 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 130 of the fixture should say "expected identifier or literal"
    And the error at line 140 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 137 of the fixture should say "leaf_build = zzz cannot build the container's fields that have no deps"
    And the error at line 138 of the fixture should say "field_defaults has no setting 'bogus'"
    And the error at line 147 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 163 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 178 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 186 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 193 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 193 of the fixture should say "tuple structs are not supported by #[container]; use named fields"
    And the error at line 192 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 196 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 197 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 198 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 203 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 202 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 211 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 209 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 210 of the fixture should say "the container has no setting 'bogus'"
    And the error at line 221 of the fixture should say "multiple #[container] attributes are not allowed"
    And the error at line 218 of the fixture should say "field_defaults() is empty, so it sets no default"
    And the error at line 219 of the fixture should say "field_defaults() is empty, so it sets no default"
    And the error at line 219 of the fixture should say "the setting 'field_defaults' is written more than once; keep one"
    And the compiler should report 46 errors

  @v0_5_0
  Scenario: #[snapfit::container] on a field is rustc's own error, never dropped silently
    Given an invalid container fixture "container_attribute_on_a_field"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "expected non-macro attribute, found attribute macro `snapfit::container`"
    And the compiler should report 1 errors

  @v0_5_0
  Scenario: A second #[container] imported under another name, or through a path no readable crate gives, cannot be told, so the struct is expanded again
    Given an invalid container fixture "container_attribute_imported_under_another_name"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "field 'config' has no snapfit attribute"
    And the error at line 20 of the fixture should say "field 'config' has no snapfit attribute"
    And the error at line 24 of the fixture should say "crate takes the path snapfit is reached through, not a string"
    And the error at line 27 of the fixture should say "field 'config' has no snapfit attribute"
    And the compiler should report 4 errors

  @v0_1_0 @regression
  Scenario Outline: An unknown dependency in a container with nothing else to wire says so in words, with no empty list
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error>"
    And every error should point at line <line> of the fixture
    And the compiler should report <errors> errors
    And the compiler output should not mention "[]"

    Examples:
      | fixture                                                    | line | errors | expected_error                                                                                            |
      | unknown_dependency_with_nothing_to_wire                    | 8    | 1      | unknown dependency 'missing' on field 'db'. The container has no other field this one can depend on       |
      | unknown_dependency_of_a_lone_transient                     | 7    | 1      | unknown dependency 'missing' on field 'handler'. The container has no other field this one can depend on  |
      | unknown_raw_dependency_with_nothing_to_wire                | 8    | 1      | unknown dependency 'missing' on field 'db'. The container has no other field this one can depend on       |
      | unknown_dependency_with_nothing_to_wire_through_a_macro    | 10   | 1      | unknown dependency 'missing' on field 'db'. The container has no other field this one can depend on       |
      | unknown_dependency_beside_itself                           | 8    | 2      | unknown dependency 'missing' on field 'db'. The container has no other field this one can depend on       |
      | unknown_dependencies_one_listed_twice_with_nothing_to_wire | 8    | 2      | unknown dependencies 'zeta, alpha' on field 'db'. The container has no other field this one can depend on |

  @v0_1_0
  Scenario: A container whose other field cannot be read is not said to have nothing else to wire
    Given an invalid container fixture "unknown_dependency_beside_a_field_without_attribute"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has no snapfit attribute"
    And the error should point at line 12 of the fixture
    And the compiler should report 1 errors
    And the compiler output should not mention "no other field"

  @v0_4_0
  Scenario: A container whose other field is read but refused still offers it for an unknown dependency
    Given an invalid container fixture "unknown_dependency_beside_a_refused_field"
    When the fixture is compiled
    Then compilation should fail with "unknown dependency 'missing' on field 'db'. You must choose between the dependencies the container can wire: [config]"
    And the error at line 12 of the fixture should say "field 'config' is a singleton, built once with no caller to pass it a context"
    And the compiler should report 2 errors
    And the compiler output should not mention "no other field"

  @v0_1_0
  Scenario: A container is declared with the attribute, never with a derive
    Given an invalid container fixture "derive_container"
    When the fixture is compiled
    Then compilation should fail with "cannot find derive macro `Container` in this scope"
    And the error should point at line 7 of the fixture

  @v0_1_0 @regression
  Scenario: A field without a lifecycle is offered only what the stable build accepts
    Given an invalid container fixture "several_field_problems"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has no snapfit attribute; add #[singleton] to have the container build it once, or #[transient] for a fresh value on every get"
    And the error should point at line 9 of the fixture
    And the compiler output should not mention "#[dispatch]"

  @v0_5_0
  Scenario: An async setting that is not true or false is refused at each field, asking for async = true
    Given an invalid container fixture "async_not_a_boolean"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "field 'db': async needs a value; write async = true to have the container await what builds the field, or leave async out"
    And the error at line 12 of the fixture should say "field 'cache': async takes true or false, not "true"; write async = true, or async = false"
    And the error at line 14 of the fixture should say "field 'queue': async takes its value after '=', not in parentheses; write async = true, or async = false"
    And the compiler should report 3 errors

  @v0_1_0
  Scenario: Every problem in the dependency graph is reported in one compile, each at its field
    Given an invalid container fixture "several_graph_problems"
    When the fixture is compiled
    Then compilation should fail with "dependency cycle: service_a depends on service_b, which depends on service_a"
    And compilation should fail with "unknown dependency 'confog' on field 'db'"
    And compilation should fail with "field 'store' has a trait-object type, which has no constructor"
    And the compiler should report 3 errors
    And the error should point at line 11 of the fixture
    And the error should point at line 17 of the fixture
    And the error should point at line 20 of the fixture

  @v0_1_0
  Scenario: Every badly declared field is reported in one compile
    Given an invalid container fixture "several_field_problems"
    When the fixture is compiled
    Then compilation should fail with "field 'config' has no snapfit attribute; add #[singleton] to have the container build it once, or #[transient] for a fresh value on every get"
    And compilation should fail with "constructor "connect" on field 'db' must be written without quotes: build = constructor(connect)"
    And the compiler should report 2 errors
    And the error should point at line 9 of the fixture
    And the error should point at line 11 of the fixture

  @v0_1_0 @regression
  Scenario: Every bad entry of deps is reported in one compile, in words, beside the attribute's other problems
    Given an invalid container fixture "several_bad_deps"
    When the fixture is compiled
    Then compilation should fail with "field 'cache': the deps entry 'config + 1' is not the name of a field; write another field's name, such as config"
    And compilation should fail with "field 'cache': the deps entry 'a::b = config' is not a label; write the setter, then '=', then the field, each a single name, such as disk = folder_files"
    And compilation should fail with "field 'mailer': 'deps = config' is not a list of fields; write the fields in square brackets, such as deps = [config]"
    And compilation should fail with "field 'clock': #[singleton] has no setting 'bogus'"
    And compilation should fail with "field 'clock': the deps entry 'parent()' names no single dependency; parent(...) is planned for a future version of snapfit and is not implemented yet"
    And the compiler should report 5 errors
    And the error should point at line 14 of the fixture
    And the error should point at line 17 of the fixture
    And the error should point at line 20 of the fixture

  @v0_1_0 @regression
  Scenario: Each field listed more than once in deps is refused once
    Given an invalid container fixture "repeated_deps"
    When the fixture is compiled
    Then compilation should fail with "field 'cache' lists 'config' in deps more than once; list each dependency once"
    And compilation should fail with "field 'cache' lists 'store' in deps more than once; list each dependency once"
    And the compiler should report 2 errors
    And the error should point at line 16 of the fixture

  @v0_1_0 @regression
  Scenario: An unknown dependency listed twice is named once
    Given an invalid container fixture "unknown_dependency_listed_twice"
    When the fixture is compiled
    Then compilation should fail with "unknown dependency 'nosuch' on field 'cache'. You must choose between the dependencies the container can wire: [config, pool]"
    And compilation should fail with "field 'cache' lists 'nosuch' in deps more than once; list each dependency once"
    And compilation should fail with "unknown dependency 'nosuch' on field 'pool'. You must choose between the dependencies the container can wire: [config, cache]"
    And the compiler should report 3 errors
    And the error should point at line 18 of the fixture
    And the error should point at line 21 of the fixture

  @v0_1_0 @regression
  Scenario: Several unknown dependencies of one field are named in the plural
    Given an invalid container fixture "several_unknown_dependencies"
    When the fixture is compiled
    Then compilation should fail with "unknown dependencies 'zeta, alpha' on field 'db'. You must choose between the dependencies the container can wire: [config]"
    And the error should point at line 12 of the fixture

  @v0_1_0 @regression
  Scenario: A raw identifier and the plain word name the same field
    Given an invalid container fixture "raw_identifier_repeated"
    When the fixture is compiled
    Then compilation should fail with "field 'db' lists 'config' in deps more than once; list each dependency once"
    And the compiler output should not mention "unknown dependency"
    And the error should point at line 12 of the fixture

  @v0_1_0 @regression
  Scenario: deps written in parentheses is refused, saying to write square brackets
    Given an invalid container fixture "parenthesised_deps"
    When the fixture is compiled
    Then compilation should fail with "field 'mailer': 'deps(config)' writes its fields in parentheses; write them in square brackets: deps = [config]"
    And the error should point at line 12 of the fixture

  @v0_5_0 @regression
  Scenario: deps given lists, an array's contents or no field in parentheses is told to write one list, never one it refuses
    Given an invalid container fixture "deps_list_in_parentheses"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "field 'cache': 'deps([config])' writes its fields in parentheses; write them in square brackets: deps = [config]"
    And the error at line 15 of the fixture should say "field 'other_cache': 'deps([config], [cache])' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
    And the error at line 17 of the fixture should say "field 'third_cache': 'deps(config; 4)' writes an array in parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
    And the compiler output should not mention "[[config]"
    And the error at line 19 of the fixture should say "field 'fourth_cache': 'deps(config + 1)' holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
    And the error at line 19 of the fixture should say "field 'fourth_cache': the deps entry 'config + 1' is not the name of a field; write another field's name, such as config"
    And the compiler output should not mention "deps = [config; 4]"
    And the compiler output should not mention "deps = [config + 1]"
    And the compiler should report 5 errors

  @v0_5_0 @regression
  Scenario: implementation given a list in parentheses is pointed to implementations, and given an array is asked for its type
    Given an invalid container fixture "implementation_list_in_parentheses"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "field 'store': 'implementation([Postgres])' writes a list in parentheses, and implementation takes one type; to list the types a factory may return, write implementations = [Postgres]"
    And the error at line 13 of the fixture should say "field 'other_store': 'implementation([u8; 4])' writes an array in parentheses, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
    And the error at line 15 of the fixture should say "field 'third_store': 'implementation([dyn Store])' writes a list in parentheses holding an entry that is no type the container can build, and implementation takes one type; write the one type the container builds after an equals sign, such as implementation = StripeGateway"
    And the compiler output should not mention "implementation = [u8; 4]"
    And the compiler output should not mention "= [dyn Store]"
    And the compiler should report 3 errors

  @v0_5_0
  Scenario: implementations given a list, an array's contents or no type in square brackets or braces is told to write one list
    Given an invalid container fixture "implementations_list_in_other_brackets"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "field 'first': 'implementations{[Postgres]}' writes its types in braces; write them in square brackets: implementations = [Postgres]"
    And the error at line 10 of the fixture should say "field 'second': 'implementations[[Postgres, Sqlite],]' leaves out the equals sign before its square brackets; write implementations = [Postgres, Sqlite]"
    And the error at line 12 of the fixture should say "field 'third': 'implementations{[]}' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 14 of the fixture should say "field 'fourth': 'implementations[u8; 4]' writes an array in square brackets; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 16 of the fixture should say "field 'fifth': 'implementations{Postgres; Sqlite; Mysql}' writes an array in braces; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the compiler output should not mention "= [["
    And the error at line 18 of the fixture should say "field 'sixth': 'implementations{dyn Store}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 18 of the fixture should say "field 'sixth': 'dyn Store' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
    And the compiler output should not mention "implementations = [u8; 4]"
    And the compiler output should not mention "= [dyn Store]"
    And the compiler should report 7 errors

  @v0_5_0
  Scenario: implementations given a list, or an array's contents, in parentheses is told to write one list
    Given an invalid container fixture "implementations_list_in_parentheses"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "field 'first': 'implementations([Postgres])' writes its types in parentheses; write them in square brackets: implementations = [Postgres]"
    And the error at line 10 of the fixture should say "field 'second': 'implementations(Postgres; 4)' writes an array in parentheses; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 12 of the fixture should say "field 'third': 'implementations([dyn Store])' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 12 of the fixture should say "field 'third': 'dyn Store' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
    And the compiler output should not mention "= [["
    And the compiler output should not mention "= [dyn Store]"
    And the compiler should report 4 errors

  @v0_5_0
  Scenario: implementation given an array in brackets is asked for the type the container builds
    Given an invalid container fixture "implementation_array_in_brackets"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "field 'store': 'implementation{u8; 4}' writes an array in braces, and implementation takes one type the container builds; write it after an equals sign, such as implementation = StripeGateway"
    And the compiler output should not mention "implementation = [u8; 4]"
    And the compiler should report 1 errors

  @v0_1_0
  Scenario Outline: Planned container features are refused until they are implemented
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "<expected_error> is planned for a future version of snapfit and is not implemented yet"
    And the error should point at line <line> of the fixture

    Examples:
      | fixture                  | line | expected_error                          |
      | planned_parent_container | 6    | #[container(parent = ...)]              |
      | planned_introspection    | 6    | #[container(introspection = true)]      |
      | generic_container        | 4    | generic parameters on container 'Repo'  |

  @v0_5_0 @regression
  Scenario: Each planned setting of the container is refused at the setting, beside the container's other problems
    Given an invalid container fixture "planned_settings_beside_others"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "#[container(introspection = true)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 11 of the fixture should say "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 12 of the fixture should say "the setting 'parent' is written more than once; keep one"
    And the error at line 15 of the fixture should say "unknown dependency 'confog'"
    And the error at line 29 of the fixture should say "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 33 of the fixture should say "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 43 of the fixture should say "#[container(introspection = true)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 43 of the fixture should say "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 44 of the fixture should say "generic parameters on container 'Generic' is planned for a future version of snapfit and is not implemented yet"
    And the error at line 50 of the fixture should say "#[container(introspection = true)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 51 of the fixture should say "the setting 'introspection' is written more than once; keep one"
    And the error at line 60 of the fixture should say "the setting 'introspection' is written more than once; keep one"
    And the compiler should report 12 errors

  @v0_5_0
  Scenario: Planned settings beside others that cannot be counted one way leave their errors at the container's name
    Given an invalid container fixture "planned_settings_counted_apart"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 15 of the fixture should say "#[container(introspection = true)] is planned for a future version of snapfit and is not implemented yet"
    And every error should point at line 15 of the fixture

  @v0_3_0 @regression
  Scenario Outline: A singleton whose type is not Clone is rustc's own error at the type its field declares
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `<type>: Clone` is not satisfied"
    And the error should point at line <line> of the fixture
    And the compiler should report 1 errors

    Examples:
      | fixture                                                       | type     | line |
      | singleton_not_clone                                           | Config   | 9    |
      | dispatched_value_not_clone                                    | Postgres | 22   |
      | singleton_not_clone_received_by_transients                    | Config   | 14   |
      | singleton_not_clone_written_by_a_macro_received_by_transients | Config   | 23   |
      | dispatched_value_not_clone_received_by_transients             | Postgres | 21   |
      | concurrent_singleton_not_clone_received_by_transients         | Config   | 16   |

  @v0_5_0 @regression
  Scenario: Each singleton whose type is not Clone is one error at its type, however many transients receive it
    Given an invalid container fixture "singletons_not_clone_received_by_transients"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `Config: Clone` is not satisfied"
    And compilation should fail with "the trait bound `Prices: Clone` is not satisfied"
    And compilation should fail with "the trait bound `Lone: Clone` is not satisfied"
    And the error should point at line 16 of the fixture
    And the error should point at line 18 of the fixture
    And the error should point at line 20 of the fixture
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: A singleton that is not Clone is reported with the transients' other problems
    Given an invalid container fixture "singleton_not_clone_and_transient_without_new"
    When the fixture is compiled
    Then compilation should fail with "the trait bound `Config: Clone` is not satisfied"
    And compilation should fail with "named `new` found for struct `Session`"
    And the error should point at line 11 of the fixture
    And the error should point at line 13 of the fixture
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario Outline: A misspelt type inside another type, such as an Arc, is one error at that word, with no parameter suggested for the container
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<expected_error>"
    And the compiler output should not mention "you might be missing a"
    And the compiler should report 1 errors

    Examples:
      | fixture                                        | line | expected_error                           |
      | misspelt_type_in_an_arc                        | 15   | cannot find type `Confg` in this scope   |
      | misspelt_type_in_an_arc_through_a_macro        | 14   | cannot find type `Confg` in this scope   |
      | undeclared_type_parameter_in_an_arc            | 7    | cannot find type `T` in this scope       |
      | misspelt_constant_in_an_arc                    | 9    | cannot find value `LENGHT` in this scope |
      | misspelt_type_in_an_arc_of_a_derived_container | 8    | cannot find type `Confg` in this scope   |
      | misspelt_type_argument_of_a_trait_object       | 19   | cannot find type `Ordr` in this scope    |

  @v0_5_0
  Scenario Outline: A misspelt trait, a misspelt type of a context or an error, a left-out lifetime, and an undeclared one in a dispatched trait are one error at that place
    Given an invalid container fixture "<fixture>"
    When the fixture is compiled
    Then the error at line <line> of the fixture should say "<expected_error>"
    And the compiler should report 1 errors

    Examples:
      | fixture                                          | line | expected_error                            |
      | misspelt_trait_in_an_arc                         | 15   | cannot find trait `Databse` in this scope |
      | misspelt_type_in_a_context                       | 14   | cannot find type `Requst` in this scope   |
      | misspelt_type_in_an_error                        | 13   | cannot find type `Confg` in this scope    |
      | lifetime_left_out_in_an_arc                      | 7    | missing lifetime specifier                |
      | lifetime_left_out_of_a_dispatched_implementation | 20   | missing lifetime specifier                |
      | lifetime_left_out_of_a_dispatched_trait          | 18   | missing lifetime specifier                |
      | undeclared_lifetime_in_a_dispatched_trait        | 18   | use of undeclared lifetime name `'a`      |

  @v0_5_0 @regression
  Scenario: The same misspelt type in two fields of a deprecated container is one error at each word
    Given an invalid container fixture "misspelt_type_in_two_fields_of_a_deprecated_container"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "cannot find type `Confg` in this scope"
    And the error at line 11 of the fixture should say "cannot find type `Confg` in this scope"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: Each misspelt type of a container is one error at that word, however its field is built, and one more where its factory names it
    Given an invalid container fixture "misspelt_types_built_in_every_way"
    When the fixture is compiled
    Then the error at line 7 of the fixture should say "cannot find type `Loger` in this scope"
    And the error at line 10 of the fixture should say "cannot find type `Dsk` in this scope"
    And the error at line 13 of the fixture should say "cannot find type `Mailr` in this scope"
    And the error at line 16 of the fixture should say "cannot find type `Clok` in this scope"
    And the error at line 19 of the fixture should say "cannot find type `Databse` in this scope"
    And the error at line 22 of the fixture should say "cannot find type `Cach` in this scope"
    And the error at line 25 of the fixture should say "cannot find type `Rout` in crate `std`"
    And the error at line 28 of the fixture should say "cannot find type `Tll` in this scope"
    And the error at line 32 of the fixture should say "cannot find type `Clok` in this scope"
    And the compiler should report 9 errors

  @v0_1_0 @regression
  Scenario: Each field whose type has no new, or whose new takes another number of arguments, is rustc's own error at that type
    Given an invalid container fixture "field_without_new"
    When the fixture is compiled
    Then compilation should fail with "named `new` found for struct `Config`"
    And compilation should fail with "named `new` found for struct `Smtp`"
    And compilation should fail with "named `new` found for struct `Cache`"
    And compilation should fail with "this function takes 0 arguments but 1 argument was supplied"
    And the error should point at line 19 of the fixture
    And the error should point at line 21 of the fixture
    And the error should point at line 25 of the fixture
    And the error should point at line 28 of the fixture
    And the error should point at line 31 of the fixture
    And the compiler should report 5 errors

  @v0_1_0 @regression
  Scenario: A field whose type a macro passes on and has no new is rustc's own error where the user wrote the type
    Given an invalid container fixture "field_without_new_through_a_macro"
    When the fixture is compiled
    Then compilation should fail with "named `new` found for struct `Config`"
    And the error should point at line 16 of the fixture
    And the compiler should report 1 errors

  @v0_3_0 @regression
  Scenario: Each implementation of a dispatched field that has no new is rustc's own error at its implementation
    Given an invalid container fixture "dispatched_field_without_new"
    When the fixture is compiled
    Then compilation should fail with "named `new` found for struct `MySql`"
    And compilation should fail with "named `new` found for struct `Postgres`"
    And the error should point at line 20 of the fixture
    And the error should point at line 23 of the fixture
    And the error should point at line 26 of the fixture
    And the compiler should report 3 errors

  @v0_1_0 @regression
  Scenario: A dependency of another type than its dependent's new takes is rustc's own error at the dependency's type
    Given an invalid container fixture "dependency_of_another_type"
    When the fixture is compiled
    Then compilation should fail with "mismatched types"
    And the error should point at line 17 of the fixture
    And the compiler should report 1 errors

  @v0_1_0 @regression
  Scenario: A dependency of another type, whose type a macro passes on, is rustc's own error where the user wrote the type
    Given an invalid container fixture "dependency_of_another_type_through_a_macro"
    When the fixture is compiled
    Then compilation should fail with "mismatched types"
    And the error should point at line 24 of the fixture
    And the compiler should report 1 errors

  @v0_1_0 @regression
  Scenario: A function that leaf_build names and a type lacks, or that takes arguments, is rustc's own error at each field of that type
    Given an invalid container fixture "leaf_build_function_missing"
    When the fixture is compiled
    Then compilation should fail with "named `connect` found for struct `Clock`"
    And compilation should fail with "this function takes 1 argument but 0 arguments were supplied"
    And the error should point at line 20 of the fixture
    And the error should point at line 23 of the fixture
    And the error should point at line 26 of the fixture
    And the compiler should report 3 errors
