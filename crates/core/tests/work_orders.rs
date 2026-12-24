use codling_core::{
    Assessment, DebtKind, History, Limits, Settings, Touch, WorkOrders, cost, rank, scan,
};
use codling_testing::{TestRepo, tangled};

#[test]
fn code_that_changes_often_outranks_worse_code_nobody_touches() {
    let repo = TestRepo::with_commit(&[
        ("quiet.py", &tangled("quiet", 30)),
        ("busy.py", &tangled("busy", 20)),
        ("fine.py", "def fine(): pass\n"),
        ("test_quiet_library.py", ""),
        ("test_busy.py", &tangled("test", 90)),
    ]);
    for i in 1..8 {
        repo.write("busy.py", &format!("{}# {i}\n", tangled("busy", 20)));
        repo.commit("change");
    }
    let root = repo.root();

    let history = History::read(root, "HEAD", 1000).unwrap();
    assert!(!history.is_shallow);
    let count = |path| history.file(path).len();
    assert_eq!((count("busy.py"), count("quiet.py")), (8, 1));

    let findings = rank(&scan(root), &history, &Limits::default());
    let names: Vec<_> = findings.iter().map(|f| f.function.name.as_str()).collect();
    assert_eq!(names, ["busy", "quiet"]);
    assert_eq!(findings[0].test.as_deref(), Some("test_busy.py"));
    assert_eq!(findings[1].test, None);

    assert_eq!(History::read(root, "HEAD", 3).unwrap().commits, 3);
}

#[test]
fn recent_changes_to_the_function_itself_matter_most() {
    let at = |age| Touch {
        age,
        is_fix: false,
        author: 1,
        spread: 1,
    };
    let recent = cost(1000, &[at(0)], &[at(0)]);
    let old = cost(1000, &[at(1500)], &[at(1500)]);
    let elsewhere = cost(1000, &[], &[at(0)]);
    let never = cost(1000, &[], &[]);
    assert!(recent > old && old > never);
    assert!(recent > elsewhere && elsewhere > never);
    assert!(cost(4000, &[at(0)], &[]) > cost(1000, &[at(0)], &[]));
}

#[test]
fn every_kind_of_debt_gets_a_turn() {
    let repo = TestRepo::with_commit(&[
        ("a.py", &format!("import b\n{}", tangled("a", 20))),
        ("b.py", &format!("import a\n{}", tangled("b", 40))),
        ("c.py", "def _gone(): pass\n"),
    ]);
    let root = repo.root();
    let scan = scan(root);
    let settings = Settings::default();
    let found = Assessment::new(&scan, &settings.limits);
    let history = History::read(root, "HEAD", 100).unwrap();
    let orders = WorkOrders::new(&scan, &found, &history, None, &settings);
    let turns: Vec<_> = orders
        .in_turns()
        .iter()
        .map(|o| (o.kind, o.name.as_str()))
        .collect();
    assert_eq!(
        turns,
        [
            (DebtKind::Tangled, "b"),
            (DebtKind::Circular, "import of b.py"),
            (DebtKind::Unused, "_gone"),
            (DebtKind::Tangled, "a"),
        ]
    );
}
