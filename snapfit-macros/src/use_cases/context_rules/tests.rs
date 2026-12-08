use super::context_violations;
use crate::domain::{BorrowedLifetimes, PlainReference, TypeName};
use crate::domain::{
    Borrowing, Construction, Context, DependencyDeclaration, DomainError, Lifecycle, SelfMention,
    StrayLifetime,
};
use crate::test_support::{container, context, dependency, prerequisites};

/// A change to a context that gives it one flaw.
type Flaw = fn(&mut Context<()>);

fn transient_report() -> DependencyDeclaration<(), ()> {
    let mut report = dependency("report", &["config"]);
    report.lifecycle = Lifecycle::Transient;
    report.context = Some(context((), Borrowing::Shared));
    report
}

fn messages_of(dependencies: Vec<DependencyDeclaration<(), ()>>) -> Vec<String> {
    context_violations(&container(dependencies))
        .iter()
        .map(DomainError::to_string)
        .collect()
}

#[test]
fn a_transient_with_a_context_snapfit_can_follow_is_accepted() {
    let mut owned = transient_report();
    owned.context = Some(context((), Borrowing::Owned));
    let mut forever = transient_report();
    forever.context = Some(context((), Borrowing::SharedStatic));
    for dependency in [
        transient_report(),
        owned,
        forever,
        dependency("config", &[]),
    ] {
        assert_eq!(messages_of(vec![dependency]), Vec::<String>::new());
    }
}

#[test]
fn a_context_on_a_singleton_is_refused() {
    let mut report = transient_report();
    report.lifecycle = Lifecycle::Singleton;
    assert_eq!(
        messages_of(vec![report]),
        [
            "field 'report' is a singleton, built once with no caller to pass it a context; remove context, or mark the field #[transient] to build it for each caller"
        ]
    );
}

#[test]
fn each_flaw_of_a_contexts_type_is_refused() {
    let exclusive = |context: &mut Context<()>| context.borrowing = Borrowing::Exclusive;
    let one_lifetime = |context: &mut Context<()>| {
        context.stray_lifetimes = vec![StrayLifetime::Named("'a".to_string())]
    };
    let lifetimes = |context: &mut Context<()>| {
        context.stray_lifetimes = vec![
            StrayLifetime::Named("'a".to_string()),
            StrayLifetime::Placeholder,
            StrayLifetime::LeftOut,
        ]
    };
    let names_self = |context: &mut Context<()>| context.self_mention = SelfMention::Present;
    let cases: [(Flaw, &str); 4] = [
        (
            exclusive,
            "field 'report' takes the context '&Request', a &mut reference, which can be neither shared among its dependencies nor cloned for them; borrow it with &, such as context = &ReportRequest, or take it owned",
        ),
        (
            one_lifetime,
            "field 'report' takes the context '&Request', which holds a lifetime snapfit cannot declare, 'a; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &ReportRequest",
        ),
        (
            lifetimes,
            "field 'report' takes the context '&Request', which holds lifetimes snapfit cannot declare, 'a, '_ and the lifetime left out of an inner reference; a context may have only its outer reference's lifetime, left out, written '_, or 'static, such as context = &ReportRequest",
        ),
        (
            names_self,
            "field 'report' takes the context '&Request', which names Self, the container in its getter but another type in its provider and its factory's inputs; name the type itself",
        ),
    ];
    for (flaw, expected) in cases {
        let mut report = transient_report();
        report.context.as_mut().map(flaw);
        assert_eq!(messages_of(vec![report]), [expected]);
    }
}

#[test]
fn every_problem_of_one_context_is_reported_together() {
    let mut report = transient_report();
    report.lifecycle = Lifecycle::Singleton;
    let context = report.context.as_mut().unwrap();
    context.borrowing = Borrowing::Exclusive;
    context.self_mention = SelfMention::Present;
    assert_eq!(messages_of(vec![report]).len(), 3);
}

#[test]
fn a_factory_transient_with_a_context_may_not_list_a_dependency_named_context() {
    let mut report = transient_report();
    report.construction = Some(Construction::Factory);
    report.prerequisites = prerequisites(&["config", "context"]);
    assert_eq!(
        messages_of(vec![report]),
        [
            "field 'report' is built by a factory whose inputs hold its context in a field named context, and it also lists a dependency named context; rename that dependency's field, or build 'report' another way"
        ]
    );
}

#[test]
fn a_dependency_named_context_is_refused_only_where_an_inputs_struct_holds_both() {
    let mut built_by_new = transient_report();
    built_by_new.prerequisites = prerequisites(&["context"]);
    let mut factory_without_context = transient_report();
    factory_without_context.context = None;
    factory_without_context.construction = Some(Construction::Factory);
    factory_without_context.prerequisites = prerequisites(&["context"]);
    for dependency in [built_by_new, factory_without_context] {
        assert_eq!(messages_of(vec![dependency]), Vec::<String>::new());
    }
}

#[test]
fn a_flaw_suggests_the_users_own_type_borrowed_plainly_when_the_adapter_gives_it() {
    let mut report = transient_report();
    let context = report.context.as_mut().unwrap();
    context.borrowing = Borrowing::Exclusive;
    context.stray_lifetimes = vec![StrayLifetime::Named("'a".to_string())];
    context.plain_reference = Some(PlainReference::new(
        TypeName::new("&Address").unwrap(),
        BorrowedLifetimes::None,
    ));
    let found = messages_of(vec![report]);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .all(|message| message.contains("such as context = &Address")),
        "{found:?}"
    );
}

#[test]
fn a_flaw_keeps_the_example_when_the_plain_spelling_holds_a_lifetime_or_self() {
    let cases = [
        (BorrowedLifetimes::Held, SelfMention::Absent),
        (BorrowedLifetimes::None, SelfMention::Present),
    ];
    for (borrowed_lifetimes, self_mention) in cases {
        let mut report = transient_report();
        let context = report.context.as_mut().unwrap();
        context.borrowing = Borrowing::Exclusive;
        context.self_mention = self_mention;
        context.plain_reference = Some(PlainReference::new(
            TypeName::new("&dyn Fn(&'a str)").unwrap(),
            borrowed_lifetimes,
        ));
        let found = messages_of(vec![report]);
        assert!(
            found[0].contains("such as context = &ReportRequest"),
            "{found:?}"
        );
    }
}
