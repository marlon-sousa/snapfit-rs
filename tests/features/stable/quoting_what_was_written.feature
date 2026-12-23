Feature: Quoting what was written

  As a Rust developer reading a message about a type or a value I wrote
  I want the message to quote it as I wrote it
  So that I can find it in my code and a screen reader reads what I typed

  @v0_5_0 @regression
  Scenario: Paths, generic arguments, operators, string literals, and the types and closures inside values are quoted as written
    Given an invalid container fixture "types_quoted_as_written"
    When the fixture is compiled
    Then the error at line 11 of the fixture should say "constructor 'Config::new' on field 'a' must be a function name, such as build = constructor(connect)"
    And the error at line 13 of the fixture should say "build = Vec::<u8>::new on field 'b' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(connect)"
    And the error at line 15 of the fixture should say "field 'c': 'context(Vec::<u8>)' writes its type in parentheses; write it after an equals sign: context = Vec::<u8>"
    And the error at line 17 of the fixture should say "field 'e': '(Foo<{ 1 < 2 }>, Foo<{ 2 > 1 }>, _)' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 19 of the fixture should say "field 'f': '([u8; 2 & 3], Foo<{ a && b }>, _)' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 21 of the fixture should say "field 'g': '(Box<dyn Fn(u8) + ?Sized>, _)' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 23 of the fixture should say "field 'h': '(std::vec::Vec<std::string::String>, std::collections::HashMap<std::string::String, u8>, _)' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 25 of the fixture should say "field 'i': '(Foo<u8, 'b>, _)' is not a type the container can build"
    And the error at line 27 of the fixture should say "field 'j': '([u8; { #[allow(unused)] let r = ..5; (|x: usize| x + 1)(f()?) }], _)' is not a type the container can build"
    And the error at line 31 of the fixture should say "crate takes the path snapfit is reached through, and 'foo("x < y , z")' is not a path; write the name the crate depends on snapfit under, such as crate = di"
    And the error at line 41 of the fixture should say "field 'report' takes the context '&'b Foo<u8, 'b>', which holds a lifetime snapfit cannot declare, 'b; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &ReportRequest"
    And the error at line 48 of the fixture should say "field 'compared': '1 < 2' is not a type the container can name"
    And the error at line 54 of the fixture should say "field 'compared': 'a < b && c > d' is not a type the container can name"
    And the error at line 56 of the fixture should say "field 'k': '([u8; { let x: Vec<u8> = v; 1 }], _)' is not a type the container can build"
    And the error at line 58 of the fixture should say "field 'l': '([u8; match N { _ => |y: u8| y }], _)' is not a type the container can build"
    And the error at line 60 of the fixture should say "field 'm': '(Foo<u8>, a < b)' is not a type the container can build"
    And the error at line 62 of the fixture should say "field 'n': '([u8; { (|x: u8| -> Vec<u8> { vec![x] })(1); 1 }], _)' is not a type the container can build"
    And the error at line 64 of the fixture should say "field 'o': '([u8; { S { a: const { 1 }, b: c < d }; 1 }], _)' is not a type the container can build"
    And the error at line 66 of the fixture should say "field 'p': '(Foo<u8>, a < b && c)' is not a type the container can build"
    And the error at line 68 of the fixture should say "field 'q': '([u8; { let S { a, b }: S<u8> = s; 1 }], _)' is not a type the container can build"
    And the error at line 70 of the fixture should say "field 'r': '([u8; { m!(a -> b < c); 1 }], _)' is not a type the container can build"
    And the compiler should report 21 errors

  @v0_5_0
  Scenario: A product, a difference and a comparison in a refused value are quoted with their spaces, setting by setting
    Given an invalid container fixture "product_quoted_as_written"
    When the fixture is compiled
    Then the error at line 10 of the fixture should say "field 'store': '([u8; 2 * 2], _)' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 12 of the fixture should say "field 'other': 'x - 1' is not a type the container can build"
    And the error at line 16 of the fixture should say "field 'third': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(fallible = 1 < 2, deps = [config])]"
    And the error at line 18 of the fixture should say "field 'fourth': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(implementation = Foo<u8>, fallible = a < b)]"
    And the error at line 20 of the fixture should say "field 'fifth': '([u8; { fn f() -> ! { loop {} } 1 }], _)' is not a type the container can build"
    And the error at line 22 of the fixture should say "field 'sixth': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(fallible = true,, deps = [config])]"
    And the error at line 24 of the fixture should say "field 'seventh': '(Foo<u8>, |x| x)' is not a type the container can build"
    And the error at line 26 of the fixture should say "field 'eighth': '([u8; { (f as fn() -> Vec<u8>)(); 1 }], _)' is not a type the container can build"
    And the error at line 28 of the fixture should say "field 'ninth': '(a < b, c > d)' is not a type the container can name"
    And the error at line 30 of the fixture should say "field 'tenth': '[Foo<u8>, |x| x]' is not a type the container can name"
    And the error at line 32 of the fixture should say "field 'eleventh': '(Foo<u8>,, |x| x)' is not a type the container can build"
    And the compiler should report 11 errors

  @v0_5_0 @regression
  Scenario: A value introspection or parent does not take is refused in snapfit's words at the setting
    Given an invalid container fixture "planned_settings_with_values_they_do_not_take"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "introspection takes true or false, not maybe; write introspection = false, or leave introspection out"
    And the error at line 9 of the fixture should say "parent takes the path of the parent container, not 3; #[container(parent = ...)] is planned for a future version of snapfit and is not implemented yet"
    And the error at line 16 of the fixture should say "introspection takes true or false, not 1; write introspection = false, or leave introspection out"
    And the compiler should report 3 errors
