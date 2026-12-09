//! Error: what is wrong with an attribute's arguments, apart from which attribute.

use derive_more::Display;

#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum ArgumentProblem {
    /// The words of darling or syn, which read the arguments.
    #[display("{_0}")]
    Unreadable(String),
    #[display("a name in the attribute cannot be blank")]
    BlankName,
    #[display("snapfit's attributes take their settings in parentheses, not after '='")]
    Assigned,
    #[display(
        "'{_0}' is not a list of fields; write the fields in square brackets, such as deps = [config]"
    )]
    DepsNotAList(String),
    /// The entries of `deps(...)`, as written between its parentheses.
    #[display(
        "'deps({_0})' writes its fields in parentheses; write them in square brackets: deps = [{_0}]"
    )]
    DepsInParentheses(String),
    #[display(
        "the deps entry '{_0}' is not the name of a field; write another field's name, such as config"
    )]
    NotAField(String),
    #[display(
        "the deps entry '{_0}' is not a label; write the setter, then '=', then the field, each a single name, such as disk = folder_files"
    )]
    NotALabel(String),
    #[display(
        "the deps entry '{_0}' names no single dependency; parent(...) is planned for a future version of snapfit and is not implemented yet"
    )]
    NotAParentDependency(String),
    #[display(
        "fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out"
    )]
    BareFallible,
    #[display(
        "fallible takes its value after '=', not in parentheses; write fallible = true, or fallible = false"
    )]
    FallibleInParentheses,
    /// The value as written, such as `"yes"`.
    #[display("fallible takes true or false, not {_0}; write fallible = true, or fallible = false")]
    NotAFallibleValue(String),
    #[display(
        "async needs a value; write async = true to have the container await what builds the field, or leave async out"
    )]
    BareAsync,
    #[display(
        "async takes its value after '=', not in parentheses; write async = true, or async = false"
    )]
    AsyncInParentheses,
    /// The value as written, such as `"yes"`.
    #[display("async takes true or false, not {_0}; write async = true, or async = false")]
    NotAnAsyncValue(String),
    #[display(
        "async in field_defaults needs a value; write async = true to have the container await what builds each field that does not say, or leave async out"
    )]
    BareDefaultAsync,
    #[display(
        "fallible in field_defaults needs a value; write fallible = true to have the container return the error of each field that does not say, or leave fallible out"
    )]
    BareDefaultFallible,
    #[display(
        "the setting 'field_defaults' needs a value, such as field_defaults(leaf_build = default)"
    )]
    BareFieldDefaults,
    #[display(
        "field_defaults takes its settings in parentheses, not after '=', such as field_defaults(async = true)"
    )]
    AssignedFieldDefaults,
    #[display(
        "field_defaults takes its settings in parentheses, not in square brackets or braces, such as field_defaults(async = true)"
    )]
    UnparenthesizedFieldDefaults,
    #[display(
        "field_defaults() is empty, so it sets no default; a container can leave field_defaults out, or name a default in it, such as field_defaults(async = true)"
    )]
    EmptyFieldDefaults,
    /// The string's own text, such as `di`.
    #[display(
        "crate takes the path snapfit is reached through, not a string; write it unquoted: crate = {_0}"
    )]
    QuotedRuntimePath(String),
    /// The value as written, such as `3`.
    #[display(
        "crate takes the path snapfit is reached through, and '{_0}' is not a path; write the name the crate depends on snapfit under, such as crate = di"
    )]
    NotARuntimePath(String),
    /// The setting's name as written, such as `crate`.
    #[display("the setting '{_0}' is written more than once; keep one")]
    RepeatedSetting(String),
    #[display("the setting 'crate' needs a value, such as crate = snapfit")]
    BareRuntimePath,
    #[display("the setting 'concurrent_build' needs a value, such as concurrent_build = true")]
    BareConcurrentBuild,
    #[display(
        "concurrent_build takes its value after '=', not in parentheses; write concurrent_build = true, or concurrent_build = false"
    )]
    ConcurrentBuildInParentheses,
    /// The value as written, such as `"true"`.
    #[display(
        "concurrent_build takes true or false, not {_0}; write concurrent_build = true, or concurrent_build = false"
    )]
    NotAConcurrentBuildValue(String),
    #[display(
        "implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway"
    )]
    BareImplementation,
    /// The type as written between the parentheses.
    #[display(
        "'implementation({_0})' writes its type in parentheses; write it after an equals sign: implementation = {_0}"
    )]
    ImplementationInParentheses(String),
    /// The string's own text, such as `DiskReader`.
    #[display(
        "implementation takes a type, not a string; write it unquoted: implementation = {_0}"
    )]
    QuotedImplementation(String),
    /// The value as written, such as `3`, `_` or `impl Reader`.
    #[display(
        "'{_0}' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    )]
    NotAnImplementationType(String),
    #[display(
        "implementations has an entry with no type between two commas; remove the extra comma, or write the type"
    )]
    BareListedImplementation,
    /// The string's own text, written as an entry of `implementations`.
    #[display(
        "implementations takes types, not strings; write each unquoted, such as implementations = [{_0}]"
    )]
    QuotedListedImplementation(String),
    /// The entry as written, such as `dyn Database` or `_`.
    #[display(
        "'{_0}' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]"
    )]
    NotAListedImplementationType(String),
    #[display(
        "implementations lists no type in its square brackets; list the types the field's factory may return, such as implementations = [Postgres, Sqlite], or remove implementations"
    )]
    EmptyImplementationList,
    #[display(
        "implementation takes one type, not a list; to list the types a factory may return, write implementations, with an s, such as implementations = [Postgres, Sqlite]"
    )]
    ListInImplementation,
    #[display(
        "implementations takes its types in square brackets, such as implementations = [Postgres, Sqlite]; to name the one type the container builds, write implementation, without an s, such as implementation = Postgres"
    )]
    ImplementationsWithoutList,
    #[display("implementation is given more than once; give the field one type to build")]
    RepeatedImplementation,
    #[display(
        "implementations is given more than once; list every type in one implementations setting"
    )]
    RepeatedImplementations,
    #[display(
        "implementation and implementations are both given; keep implementation for the one type the container builds, or implementations, beside build = factory, for the types its factory may return"
    )]
    BothImplementationKeys,
    #[display(
        "context needs a type; write the type the field's getter takes, such as context = &ReportRequest"
    )]
    BareContext,
    /// The type as written between the parentheses.
    #[display(
        "'context({_0})' writes its type in parentheses; write it after an equals sign: context = {_0}"
    )]
    ContextInParentheses(String),
    /// The string's own text, such as `&ReportRequest`.
    #[display("context takes a type, not a string; write it unquoted: context = {_0}")]
    QuotedContext(String),
    /// The value as written, such as `3`, `_` or `impl Read`.
    #[display(
        "'{_0}' is not a type the container can name; write the type in full, such as context = &ReportRequest"
    )]
    NotAContextType(String),
    /// The context as written, and the type macro in it, such as `request_type!`.
    #[display(
        "'{context}' is written with the type macro '{type_macro}', and snapfit cannot check the references, lifetimes or Self it writes; write the type itself, such as context = &ReportRequest"
    )]
    TypeMacroInContext { context: String, type_macro: String },
    #[display("context is given more than once; give the field one context")]
    RepeatedContext,
    #[display(
        "error needs a type; write the type of the error that building the field returns, such as error = OpenFailed"
    )]
    BareError,
    /// The type as written between the parentheses.
    #[display(
        "'error({_0})' writes its type in parentheses; write it after an equals sign: error = {_0}"
    )]
    ErrorInParentheses(String),
    /// The string's own text, such as `OpenFailed`.
    #[display("error takes a type, not a string; write it unquoted: error = {_0}")]
    QuotedError(String),
    /// The value as written, such as `3`, `_`, `impl Error` or `Self`.
    #[display(
        "'{_0}' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed"
    )]
    NotAnErrorType(String),
    #[display("error is given more than once; give the field one error type")]
    RepeatedError,
}
