//! Error: what is wrong with an attribute's arguments, apart from which attribute.

use derive_more::Display;

use crate::domain::Lifecycle;

mod boolean;
mod enclosure;
mod list_setting;
mod shape;
mod type_setting;

pub(crate) use boolean::BooleanProblem;
use enclosure::in_parentheses;
pub(crate) use enclosure::{
    Brackets, Enclosed, EnclosedList, EnclosedType, Enclosure, ListEntries, SuggestedType,
};
use list_setting::ListSetting;
pub(crate) use shape::{BracedWord, BuildSetting, ListedSetting, SettingList, ShapeProblem};
use type_setting::{TypeSetting, list_in_implementation};

#[derive(Debug, Clone, PartialEq, Eq, Display)]
pub(crate) enum ArgumentProblem {
    /// The words of darling or syn, which read the arguments.
    #[display("{_0}")]
    Unreadable(String),
    /// A setting that takes `true` or `false`, written another way.
    #[display("{_0}")]
    Boolean(BooleanProblem),
    /// A setting's value written in a shape the setting does not take.
    #[display("{_0}")]
    Shape(Box<ShapeProblem>),
    #[display("a name in the attribute cannot be blank")]
    BlankName,
    #[display("snapfit's attributes take their settings in parentheses, not after '='")]
    Assigned,
    /// The attribute's lifecycle, the brackets its settings are written in
    /// instead, and the settings as written.
    #[display(
        "snapfit's attributes take their settings in parentheses, not in {brackets}; write {}",
        in_parentheses(*lifecycle, value)
    )]
    InBrackets {
        lifecycle: Lifecycle,
        brackets: Brackets,
        value: String,
    },
    #[display(
        "'{_0}' is not a list of fields; write the fields in square brackets, such as deps = [config]"
    )]
    DepsNotAList(String),
    /// `deps(...)`, `deps[...]` or `deps{...}`, with the entries to list.
    #[display("{}", ListSetting::Deps.enclosed(_0))]
    DepsEnclosed(Box<EnclosedList>),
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
        "the setting 'field_defaults' needs a value, such as field_defaults(leaf_build = default)"
    )]
    BareFieldDefaults,
    #[display(
        "field_defaults takes its settings in parentheses, not after '=', such as field_defaults(async = true)"
    )]
    AssignedFieldDefaults,
    #[display(
        "field_defaults takes its settings in parentheses, not in {_0}, such as field_defaults(async = true)"
    )]
    FieldDefaultsInBrackets(Brackets),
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
    #[display(
        "implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway"
    )]
    BareImplementation,
    /// The brackets right after the word, the type between them as
    /// written, and the type to write after `=` instead.
    #[display("{}", TypeSetting::Implementation.enclosed(_0))]
    ImplementationEnclosed(Box<EnclosedType>),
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
    /// `implementations[...]`, `implementations{...}`, or a list in any
    /// brackets, with the types to list.
    #[display("{}", ListSetting::Implementations.enclosed(_0))]
    ImplementationsEnclosed(Box<EnclosedList>),
    /// `implementation` with lists in brackets right after its word.
    #[display("{}", list_in_implementation(_0))]
    ImplementationEnclosedList(Box<EnclosedList>),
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
    /// The brackets right after the word, the type between them as
    /// written, and the type to write after `=` instead.
    #[display("{}", TypeSetting::Context.enclosed(_0))]
    ContextEnclosed(Box<EnclosedType>),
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
    /// The brackets right after the word, the type between them as
    /// written, and the type to write after `=` instead.
    #[display("{}", TypeSetting::Error.enclosed(_0))]
    ErrorEnclosed(Box<EnclosedType>),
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
