//! Entity: the domain's data, free of any compiler type.

mod declaration;
mod dispatch_plan;
mod dispatched_trait;
mod dispatched_type;
mod errors;
mod names;
mod plan;

pub(crate) use declaration::{
    BorrowedLifetimes, Borrowing, BuilderMethods, Concurrency, ConcurrencySetting, Construction,
    Constructor, ContainerDeclaration, Context, DependencyDeclaration, Execution, Fallibility,
    FieldDefaults, FieldSetting, Implementation, Introspection, Lifecycle, ParentSetting,
    PlainReference, Prerequisite, SelfMention, StrayLifetime, TypeParameters, TypeShape,
    TypeSpelling, VariantNaming,
};
pub(crate) use dispatch_plan::{DispatchPlan, ForwardedItem, Rebuilding};
pub(crate) use dispatched_trait::{
    Annotated, AssociatedTypeShape, DispatchArguments, DispatchAttribute, DispatchSetting,
    ItemPosition, MethodShape, PlacedItem, Presence, Receiver, ReturnShape, RuntimeValue, Safety,
    SelfBound, SelfUse, SettingPosition, TraitDeclaration, TraitItem, TraitItemDeclaration,
};
pub(crate) use dispatched_type::{
    AttributePosition, Dispatch, DispatchExtension, DispatchedTypeDeclaration,
    DispatchedTypeFallback, DispatchedTypePlan, Respelling, Variant, WrittenType,
};
pub(crate) use errors::{
    Accepted, ArgumentProblem, AsyncProblem, AttributeProblem, BooleanProblem, Brackets,
    BuildProblem, BuilderProblem, ContextFlaw, ContextProblem, DeclarationProblem, DefaultBuild,
    DispatchAttributeKind, DispatchProblem, DispatchSubject, DomainError, DomainErrors, Enclosed,
    EnclosedList, EnclosedType, Enclosure, Feature, FeatureProblem, GraphProblem, ItemProblem,
    LifecyclePosition, ListEntries, Pipeline, SettingPlace, SettingProblem, SettingSource,
    StaticDispatchProblem, SuggestedType, Suggestion, TraitObjectProblem, TypedErrorProblem,
    Unreadability,
};
pub(crate) use names::{
    ConstantName, ContainerName, DependencyName, FunctionName, MacroName, MethodName, SetterName,
    TraitName, TypeKey, TypeName,
};
pub(crate) use plan::{
    Binding, Call, Check, ConstructionPlan, ContextPassing, Delivery, ErrorReport, FreshValues,
    Gathering, Link, Sharing, Step, Wrapping,
};
