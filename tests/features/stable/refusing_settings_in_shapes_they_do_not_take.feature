Feature: Refusing settings written in shapes they do not take

  As a Rust developer who wrote a setting in a shape snapfit does not take
  I want snapfit to say in its own words what I wrote and what to write
  So that I am never left with words of syn or darling about tokens I cannot see

  @v0_5_0 @regression
  Scenario: A setting syn cannot read is refused in snapfit's words, each setting beside it points at itself, and a copy of it is refused as written again
    Given an invalid container fixture "settings_in_shapes_syn_cannot_read"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "'crate(snapfit) = snapfit' writes its value both in parentheses and after an equals sign; write it once, after the equals sign"
    And the error at line 13 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 17 of the fixture should say "field 'config': 'build = builder{start = open}' writes what builder takes in braces; write it in parentheses: build = builder(start = open)"
    And the error at line 18 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 21 of the fixture should say "field 'other': 'build = constructor{open}' writes what constructor takes in braces; write it in parentheses: build = constructor(open)"
    And the error at line 24 of the fixture should say "field 'report': 'context[Config] = std::collections::HashMap<u8, u8>' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"
    And the error at line 25 of the fixture should say "field 'report': 'deps[config] = [other]' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"
    And the error at line 26 of the fixture should say "field 'report': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 27 of the fixture should say "field 'report': the setting 'fallible' is written more than once; keep one"
    And the error at line 27 of the fixture should say "field 'report': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 42 of the fixture should say "field 'config': 'build = builder{start = open}' writes what builder takes in braces; write it in parentheses: build = builder(start = open)"
    And the error at line 42 of the fixture should say "field 'config': fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 46 of the fixture should say "field 'config': 'build = default{a = b}' is not a way of building; write build = default, build = factory, build = builder, or build = constructor(connect)"
    And the error at line 48 of the fixture should say "field 'other': 'build = factory{x}' is not a way of building; write build = default, build = factory, build = builder, or build = constructor(connect)"
    And the error at line 50 of the fixture should say "field 'third': 'fallible{true} =' writes its value in braces and nothing after its equals sign; write the value after the equals sign"
    And the error at line 52 of the fixture should say "field 'fourth': a field's attribute takes no setting leaf_build; leave it out"
    And the error at line 54 of the fixture should say "field 'fifth': #[singleton] has no setting 'leaf_build'; its settings are deps, build, implementation, implementations, async and fallible"
    And the error at line 56 of the fixture should say "field 'sixth': 'deps(a::<b>)' writes its fields in parentheses; write them in square brackets: deps = [a::<b>]"
    And the error at line 61 of the fixture should say "'crate(snapfit) = snapfit' writes its value both in parentheses and after an equals sign; write it once, after the equals sign"
    And the error at line 62 of the fixture should say "the setting 'crate' is written more than once; keep one"
    And the error at line 62 of the fixture should say "'crate(snapfit) = snapfit' writes its value both in parentheses and after an equals sign; write it once, after the equals sign"
    And the compiler should report 21 errors

  @v0_5_0
  Scenario: A setting of field_defaults syn cannot read is refused in snapfit's words beside the others
    Given an invalid container fixture "defaults_in_shapes_syn_cannot_read"
    When the fixture is compiled
    Then the error at line 12 of the fixture should say "'async[true] = true' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"
    And the error at line 13 of the fixture should say "fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    And the error at line 15 of the fixture should say "concurrent_build takes true or false, not maybe; write concurrent_build = true, or concurrent_build = false"
    And the error at line 22 of the fixture should say "'leaf_build = constructor{open}' writes what constructor takes in braces; write it in parentheses: leaf_build = constructor(open)"
    And the error at line 28 of the fixture should say "'leaf_build = builder{start = open}' writes what builder takes in braces; write leaf_build = default, or leaf_build = constructor(open)"
    And the error at line 34 of the fixture should say "leaf_build takes its value after '=', not in square brackets; write leaf_build = default"
    And the error at line 40 of the fixture should say "'leaf_build = factory{x = y}' is not a way of building; write leaf_build = default, or leaf_build = constructor(open)"
    And the error at line 46 of the fixture should say "'field_defaults(fallible = true) = x' writes field_defaults both in parentheses and after an equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)"
    And the error at line 52 of the fixture should say "field_defaults takes no setting build; leave it out"
    And the error at line 58 of the fixture should say "'field_defaults(fallible = true) =' writes field_defaults in parentheses and nothing after its equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)"
    And the error at line 64 of the fixture should say "#[container(...)] takes leaf_build only inside field_defaults; write it there, such as field_defaults(leaf_build = constructor(open))"
    And the error at line 71 of the fixture should say "'async[true] = true' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"
    And the error at line 72 of the fixture should say "the setting 'async' is written more than once; keep one"
    And the compiler should report 13 errors

  @v0_5_0
  Scenario: A builder with a setting it refuses is not offered as what to write
    Given an invalid container fixture "builder_settings_refused_in_shapes"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "field 'config': 'build = builder{foo = bar}' writes what builder takes in braces; write build = default, build = factory, build = builder, or build = constructor(connect)"
    And the error at line 11 of the fixture should say "build on field 'other' takes its value after '=', not in parentheses; write build = default, build = factory, build = builder, or build = constructor(connect)"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: A build or a crate written in brackets is told to write its value after an equals sign
    Given an invalid container fixture "build_and_crate_in_brackets"
    When the fixture is compiled
    Then the error at line 7 of the fixture should say "crate takes the path snapfit is reached through after '=', not in square brackets; write crate = snapfit"
    And the error at line 9 of the fixture should say "build on field 'config' takes its value after '=', not in parentheses; write build = default"
    And the error at line 11 of the fixture should say "build on field 'other' takes its value after '=', not in square brackets; write build = constructor(open)"
    And the error at line 13 of the fixture should say "build on field 'third' takes its value after '=', not in braces; write build = default, build = factory, build = builder, or build = constructor(connect)"
    And the compiler should report 4 errors

  @v0_5_0 @regression
  Scenario: A planned setting written in brackets is refused as planned, and introspection holding no true is told to write false
    Given an invalid container fixture "planned_settings_in_brackets"
    When the fixture is compiled
    Then the error at line 7 of the fixture should say "#[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 13 of the fixture should say "#[container(introspection = true)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 19 of the fixture should say "introspection takes its value after '=', not in square brackets; write introspection = false, or leave introspection out"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: A value in brackets a macro passes as an expression is refused as when written by hand
    Given an invalid container fixture "deps_in_brackets_through_an_expr"
    When the fixture is compiled
    Then the error at line 13 of the fixture should say "field 'cache': 'deps[config]' leaves out the equals sign before its square brackets; write deps = [config]"
    And the error at line 15 of the fixture should say "build on field 'pool' takes its value after '=', not in parentheses; write build = default"
    And the compiler should report 2 errors

  @v0_5_0
  Scenario: async and a default in brackets a macro passes as an expression are refused as when written by hand
    Given an invalid container fixture "async_in_brackets_through_an_expr"
    When the fixture is compiled
    Then the error at line 9 of the fixture should say "fallible takes its value after '=', not in square brackets; write fallible = true, or fallible = false"
    And the error at line 11 of the fixture should say "field 'config': async takes its value after '=', not in parentheses; write async = true, or async = false"
    And the compiler should report 2 errors

  @v0_5_0 @regression
  Scenario: A path from the root is quoted as written
    Given an invalid container fixture "root_paths_in_messages"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "field 'store': '::std::vec::Vec<_>' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 17 of the fixture should say "field 'path' takes the context '&'b ::std::path::Path', which holds a lifetime snapfit cannot declare, 'b; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &::std::path::Path"
    And the error at line 19 of the fixture should say "field 'name' takes the context '&'b Box<dyn Fn() -> ::std::string::String>', which holds a lifetime snapfit cannot declare, 'b; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &Box<dyn Fn() -> ::std::string::String>"
    And the compiler should report 3 errors

  @v0_5_0 @regression
  Scenario: A qualified path, a group and a single colon are quoted as written
    Given an invalid container fixture "qualified_paths_in_messages"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "field 'store': '(u8, <Vec<u8> as IntoIterator>::Item, _)' is not a type the container can build"
    And the error at line 10 of the fixture should say "field 'other': '(Box<dyn Iterator<Item: (Clone)>>, impl (Fn(u8)), [u8; (2)])' is not a type the container can build"
    And the error at line 19 of the fixture should say "field 'item' takes the context '&'b <Vec<u8> as IntoIterator>::Item'"
    And the error at line 21 of the fixture should say "field 'pair' takes the context '(&'b <Vec<u8> as IntoIterator>::Item, u8)'"
    And the compiler should report 4 errors
