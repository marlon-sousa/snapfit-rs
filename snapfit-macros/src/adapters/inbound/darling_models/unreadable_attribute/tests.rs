use super::*;

fn problem(words: &str) -> ArgumentProblem {
    ArgumentProblem::Unreadable(words.to_owned())
}

fn refused() -> Vec<Placed<ArgumentProblem>> {
    vec![
        Placed::new(Place::at(0), problem("first")),
        Placed::new(Place::at(2), problem("second")),
    ]
}

#[test]
fn with_nothing_refused_the_reading_stands() {
    let read: Result<ReadAttribute<u8>, UnreadableAttribute<u8>> = Ok(ReadAttribute::new(3));
    assert!(matches!(
        with_refusals(read, Vec::new(), Vec::new()),
        Ok(ReadAttribute { settings: 3, .. })
    ));
}

#[test]
fn settings_that_read_beside_a_refused_one_follow_it_each_read_alone_before_the_repeats() {
    let alone = vec![Placed::new(Place::at(1), 7_u8)];
    let read = ReadAttribute {
        settings: 3_u8,
        repeated: vec![Placed::new(Place::at(3), problem("again"))],
        copies: vec![Placed::new(Place::at(3), 7_u8)],
    };
    let unreadable = with_refusals(Ok(read), refused(), alone.clone()).unwrap_err();

    assert_eq!(
        unreadable.problem,
        Placed::new(Place::at(0), problem("first"))
    );
    assert_eq!(
        unreadable.further,
        [
            Placed::new(Place::at(2), problem("second")),
            Placed::new(Place::at(3), problem("again"))
        ]
    );
    assert_eq!(unreadable.settings, alone);
}

#[test]
fn darlings_problems_follow_the_refused_settings_and_every_setting_is_read_alone() {
    let darling = UnreadableAttribute {
        problem: Placed::new(Place::Attribute, problem("darling")),
        further: vec![Placed::new(Place::at(1), problem("again"))],
        settings: vec![Placed::new(Place::at(1), 5_u8)],
    };
    let alone = vec![
        Placed::new(Place::at(1), 5_u8),
        Placed::new(Place::at(3), 5_u8),
    ];
    let unreadable = with_refusals(Err(darling), refused(), alone.clone()).unwrap_err();

    let further: Vec<ArgumentProblem> = unreadable
        .further
        .into_iter()
        .map(|placed| placed.value)
        .collect();
    assert_eq!(unreadable.problem.value, problem("first"));
    assert_eq!(
        further,
        [problem("second"), problem("darling"), problem("again")]
    );
    assert_eq!(unreadable.settings, alone);
}
