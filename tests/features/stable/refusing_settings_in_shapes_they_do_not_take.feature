Feature: Refusing settings written in shapes they do not take

  As a Rust developer who wrote a setting in a shape snapfit does not take
  I want snapfit to say in its own words what I wrote and what to write
  So that I am never left with words of syn or darling about tokens I cannot see

  @v0_5_0 @regression
  Scenario: A path from the root is quoted as written
    Given an invalid container fixture "root_paths_in_messages"
    When the fixture is compiled
    Then the error at line 8 of the fixture should say "field 'store': '::std::vec::Vec<_>' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    And the error at line 17 of the fixture should say "field 'path' takes the context '&'b ::std::path::Path', which holds a lifetime snapfit cannot declare, 'b; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &::std::path::Path"
    And the error at line 19 of the fixture should say "field 'name' takes the context '&'b Box<dyn Fn() -> ::std::string::String>', which holds a lifetime snapfit cannot declare, 'b; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &Box<dyn Fn() -> ::std::string::String>"
    And the compiler should report 3 errors
