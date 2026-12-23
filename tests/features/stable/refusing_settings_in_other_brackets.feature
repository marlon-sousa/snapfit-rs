Feature: Refusing settings written in square brackets or braces

  As a Rust developer who wrote a setting in the wrong brackets
  I want snapfit to name the brackets I wrote and the ones it takes
  So that I am never told about parentheses I did not write, nor left with a setting read as if I had

  @v0_5_0 @regression
  Scenario: Every setting of a field written in square brackets or braces is refused beside the others, at the field's attribute
    Given an invalid container fixture "settings_in_other_brackets"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "field 'config': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default)]"
    And the error at line 15 of the fixture should say "field 'cache': 'deps[config]' leaves out the equals sign before its square brackets; write deps = [config]"
    And the error at line 17 of the fixture should say "field 'pool': 'deps{config}' writes its fields in braces; write them in square brackets: deps = [config]"
    And the error at line 17 of the fixture should say "field 'pool': fallible takes its value after '=', not in braces; write fallible = true, or fallible = false"
    And the error at line 22 of the fixture should say "field 'store': 'implementation{Disk}' writes its type in braces; write it after an equals sign: implementation = Disk"
    And the error at line 24 of the fixture should say "field 'report': 'context[Config]' writes its type in square brackets; write it after an equals sign: context = Config"
    And the error at line 24 of the fixture should say "field 'report': 'error{Config}' writes its type in braces; write it after an equals sign: error = Config"
    And the compiler should report 7 errors

  @v0_5_0 @regression
  Scenario: A dispatch attribute written in square brackets or braces is refused at the attribute
    Given an invalid container fixture "dispatch_attributes_in_other_brackets"
    When the fixture is compiled
    Then the error at line 16 of the fixture should say "static_dispatch_for cannot be read: it takes its settings in parentheses, not in square brackets; write it as static_dispatch_for(Database as Db)"
    And the error at line 17 of the fixture should say "extend_static_dispatch cannot be read: it takes its settings in parentheses, not in braces; write it as extend_static_dispatch(Db, [Postgres])"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: What to write instead of settings in other brackets leaves out their empty entries
    Given an invalid container fixture "empty_entries_in_other_brackets"
    When the fixture is compiled
    Then the error at line 14 of the fixture should say "static_dispatch_for cannot be read: it takes its settings in parentheses, not in braces; write it as static_dispatch_for(Database as Db)"
    And the error at line 15 of the fixture should say "extend_static_dispatch cannot be read: it takes its settings in parentheses, not in square brackets; write it as extend_static_dispatch(Db, [Postgres, Sqlite])"
    And the error at line 19 of the fixture should say "field 'cache': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default, deps = [config])]"
    And the error at line 21 of the fixture should say "field 'pool': snapfit's attributes take their settings in parentheses, not in braces; write #[singleton(deps = [config, cache])]"
    And the compiler should report 4 errors

  @v0_5_0 @regression
  Scenario: Settings in square brackets or braces written through a macro are refused as when written by hand
    Given an invalid container fixture "settings_in_other_brackets_through_a_macro"
    When the fixture is compiled
    Then the error at line 23 of the fixture should say "field 'config': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default)]"
    And the error at line 40 of the fixture should say "field 'config': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default)]"
    And the error at line 25 of the fixture should say "field 'cache': 'deps{config}' writes its fields in braces; write them in square brackets: deps = [config]"
    And the error at line 21 of the fixture should say "static_dispatch_for cannot be read: it takes its settings in parentheses, not in braces; write it as static_dispatch_for(Database as Db)"
    And the error at line 38 of the fixture should say "static_dispatch_for cannot be read: it takes its settings in parentheses, not in square brackets; write it as static_dispatch_for(Database as Ob)"
    And the compiler should report 5 errors

  @v0_5_0
  Scenario: The macros' own arguments in square brackets or braces are read as if in parentheses
    # Rust hands an attribute macro only what its brackets hold.
    Given an invalid container fixture "macro_arguments_in_other_brackets"
    When the fixture is compiled
    Then the error at line 6 of the fixture should say "crate takes the path snapfit is reached through, not a string; write it unquoted: crate = snapfit"
    And the error at line 11 of the fixture should say "concurrent_build takes its value after '=', not in square brackets; write concurrent_build = true, or concurrent_build = false"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: A setting that takes types, written with brackets right after its word, is told the type to write after an equals sign
    Given an invalid container fixture "type_settings_in_other_brackets"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "field 'first': 'implementations[Disk, Memory]' leaves out the equals sign before its square brackets; write implementations = [Disk, Memory]"
    And the error at line 17 of the fixture should say "field 'second': 'implementations{Disk}' writes its types in braces; write them in square brackets: implementations = [Disk]"
    And the error at line 19 of the fixture should say "field 'third': 'implementations[]' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 21 of the fixture should say "field 'fourth': implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway"
    And the error at line 23 of the fixture should say "field 'fifth': 'implementation(Disk, Memory)' names several types in parentheses, and implementation takes one; to list the types a factory may return, write implementations = [Disk, Memory]"
    And the error at line 25 of the fixture should say "field 'report': 'context[u8; 4]' writes its type in square brackets; write it after an equals sign: context = [u8; 4]"
    And the error at line 25 of the fixture should say "field 'report': error needs a type; write the type of the error that building the field returns, such as error = OpenFailed"
    And the error at line 27 of the fixture should say "field 'summary': 'context{Config, Disk}' writes its type in braces; write it after an equals sign: context = (Config, Disk)"
    And the error at line 27 of the fixture should say "field 'summary': 'error(Config,)' writes its type in parentheses; write it after an equals sign: error = Config"
    And the compiler should report 9 errors

  @v0_5_0
  Scenario: A container's setting written in square brackets or braces is refused beside the others, at the setting
    Given an invalid container fixture "container_settings_in_other_brackets"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "concurrent_build takes its value after '=', not in braces; write concurrent_build = true, or concurrent_build = false"
    And the error at line 9 of the fixture should say "async takes its value after '=', not in square brackets; write async = true, or async = false"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: What brackets right after a field setting's word hold is read as its value, so that the container checks it beside the refusal of the brackets
    Given an invalid container fixture "bracket_contents_read_by_the_container"
    When the fixture is compiled
    Then the error at line 18 of the fixture should say "field 'cache': 'deps(cnfig)' writes its fields in parentheses; write them in square brackets: deps = [cnfig]"
    And the error at line 18 of the fixture should say "unknown dependency 'cnfig' on field 'cache'"
    And the error at line 20 of the fixture should say "field 'other_cache': 'deps[config, config]' leaves out the equals sign before its square brackets; write deps = [config, config]"
    And the error at line 20 of the fixture should say "field 'other_cache' lists 'config' in deps more than once; list each dependency once"
    And the error at line 22 of the fixture should say "field 'third_cache': 'deps{a::b}' writes its fields in braces; write them in square brackets: deps = [a::b]"
    And the error at line 22 of the fixture should say "unknown dependency 'a::b' on field 'third_cache'"
    And the error at line 24 of the fixture should say "field 'store': 'implementations{Postgres}' writes its types in braces; write them in square brackets: implementations = [Postgres]"
    And the error at line 24 of the fixture should say "field 'store' names implementations, which only a field of a dispatched type built by build = factory takes"
    And the error at line 26 of the fixture should say "field 'report': 'context(&Config)' writes its type in parentheses; write it after an equals sign: context = &Config"
    And the error at line 26 of the fixture should say "field 'report' is a singleton, built once with no caller to pass it a context"
    And the error at line 28 of the fixture should say "field 'other_report': 'error(std::io::Error)' writes its type in parentheses; write it after an equals sign: error = std::io::Error"
    And the error at line 28 of the fixture should say "field 'other_report' names an error type but cannot fail"
    And the error at line 30 of the fixture should say "field 'third_report': 'implementation(Postgres)' writes its type in parentheses; write it after an equals sign: implementation = Postgres"
    And the error at line 30 of the fixture should say "field 'third_report' names an implementation, but its type holds no trait object"
    And the error at line 32 of the fixture should say "field 'fourth_cache': 'deps(disk = config)' writes its fields in parentheses; write them in square brackets: deps = [disk = config]"
    And the error at line 32 of the fixture should say "the dependency 'disk = config' of field 'fourth_cache' has a label, which names a builder setter"
    And the error at line 34 of the fixture should say "field 'fifth_cache': 'deps[parent(config)]' leaves out the equals sign before its square brackets; write deps = [parent(config)]"
    And the error at line 34 of the fixture should say "parent dependency 'parent(config)' on dependency 'fifth_cache' is planned for a future version of snapfit"
    And the compiler should report 18 errors

  @v0_5_0
  Scenario: Each entry or type in brackets right after a setting's word that the setting refuses is refused as it would be after an equals sign, beside the refusal of the brackets
    Given an invalid container fixture "bracket_contents_refused_as_after_an_equals_sign"
    When the fixture is compiled
    Then the error at line 15 of the fixture should say "field 'cache': 'deps(config + 1, parent())' holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
    And the error at line 15 of the fixture should say "field 'cache': the deps entry 'config + 1' is not the name of a field; write another field's name, such as config"
    And the error at line 15 of the fixture should say "field 'cache': the deps entry 'parent()' names no single dependency; parent(...) is planned for a future version of snapfit and is not implemented yet"
    And the error at line 17 of the fixture should say "field 'store': 'implementation[dyn Store]' writes its type in square brackets; write its type after an equals sign, such as implementation = StripeGateway"
    And the error at line 17 of the fixture should say "field 'store': 'dyn Store' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 19 of the fixture should say "field 'other_store': 'implementations{Postgres, impl Store}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the error at line 19 of the fixture should say "field 'other_store': 'impl Store' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
    And the error at line 21 of the fixture should say "field 'report': 'context(impl Fn())' writes its type in parentheses; write its type after an equals sign, such as context = &ReportRequest"
    And the error at line 21 of the fixture should say "field 'report': 'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest"
    And the error at line 21 of the fixture should say "writes its type in braces; write its type after an equals sign, such as error = OpenFailed"
    And the error at line 21 of the fixture should say "field 'report': error takes a type, not a string; write it unquoted: error = io"
    And the compiler should report 11 errors

  @v0_5_0
  Scenario: Brackets right after a setting's word whose contents a value after an equals sign would not read are only refused, and nothing they hold is checked
    Given an invalid container fixture "bracket_contents_only_refused"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "field 'store': 'implementations([])' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the compiler output should not mention "holds no implementation"
    And the error at line 19 of the fixture should say "holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    And the compiler output should not mention "not strings"
    And the error at line 25 of the fixture should say "field 'report': 'context(impl Fn(); 4)' writes its type in parentheses; write its type after an equals sign, such as context = &ReportRequest"
    And the error at line 31 of the fixture should say "field 'report': 'error(Foo Bar; 4)' writes its type in parentheses; write its type after an equals sign, such as error = OpenFailed"
    And the compiler output should not mention "is not a type the container can name"
    And the error at line 37 of the fixture should say "field 'store': 'implementations[[u8; 4]]' leaves out the equals sign before its square brackets; write implementations = [[u8; 4]]"
    And the error at line 37 of the fixture should say "field 'store' names implementations, which only a field of a dispatched type built by build = factory takes"
    And the error at line 43 of the fixture should say "field 'report': 'implementation([u8; 4])' writes an array in parentheses, and implementation takes one type the container builds"
    And the error at line 49 of the fixture should say "field 'report': 'implementation([Postgres])' writes a list in parentheses, and implementation takes one type"
    And the compiler output should not mention "holds no trait object"
    And the compiler should report 8 errors
