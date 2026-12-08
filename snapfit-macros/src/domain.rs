//! Entity: the domain's data, free of any compiler type.

mod build;
mod declaration;
mod dispatch_plan;
mod dispatched_trait;
mod dispatched_type;
mod errors;
mod names;
mod plan;

pub(crate) use build::FeatureGate;
pub(crate) use declaration::{
    BorrowedLifetimes, Borrowing, BuilderMethods, Construction, Constructor, ContainerDeclaration,
    Context, DependencyDeclaration, Execution, Fallibility, Implementation, Introspection,
    Lifecycle, ParentSetting, PlainReference, Prerequisite, SelfMention, StrayLifetime,
    TypeParameters, TypeShape, VariantNaming,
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
    ArgumentProblem, AsyncProblem, AttributeProblem, BuildProblem, BuilderProblem, ContextFlaw,
    ContextProblem, DeclarationProblem, DispatchAttributeKind, DispatchProblem, DispatchSubject,
    DomainError, DomainErrors, Feature, FeatureProblem, GraphProblem, InfallibleBuild, ItemProblem,
    Pipeline, SettingPlace, SettingProblem, StaticDispatchProblem, Suggestion, TraitObjectProblem,
    TypedErrorProblem, Unreadability,
};
pub(crate) use names::{
    ConstantName, ContainerName, DependencyName, FunctionName, MacroName, MethodName, SetterName,
    TraitName, TypeName,
};
pub(crate) use plan::{
    Call, ConstructionPlan, ContextPassing, Delivery, ErrorReport, Link, Step, Wrapping,
};
