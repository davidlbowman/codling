use codling_core::{
    Assessment, Change, CommitScanner, Limits, Settings, branch_start, compare, scan, timeline,
};
use codling_testing::{TestRepo, tangled};

/// On a branch that improves `a.py` and adds debt in `c.py`.
fn repo_with_branch() -> TestRepo {
    let repo = TestRepo::with_commit(&[("a.py", &tangled("a", 30)), ("b.py", &tangled("b", 30))]);
    repo.git(&["switch", "-qc", "work"]);
    repo.write("a.py", &tangled("a", 5));
    repo.write("c.py", &tangled("c", 20));
    repo.commit("work");
    repo
}

#[test]
fn compares_a_branch_with_where_it_started() {
    let repo = repo_with_branch();
    // Moving code is neither better nor worse.
    repo.rename("b.py", "moved.py");
    let root = repo.root();

    let settings = Settings::default();
    let start = branch_start(root, &settings).unwrap();
    let before = CommitScanner::default()
        .scan(root, &start, &settings)
        .unwrap();
    let after = scan(root);
    let limits = Limits::default();
    let result = compare(
        &Assessment::new(&before, &limits),
        &Assessment::new(&after, &limits),
    );
    let names =
        |changes: &[Change]| -> Vec<String> { changes.iter().map(|c| c.name.clone()).collect() };
    assert_eq!(names(&result.worse), ["c"]);
    assert_eq!(names(&result.better), ["a"]);
    assert!(result.power_after > result.power_before);
}

#[test]
fn a_branch_joins_the_timeline_when_it_lands() {
    let repo = repo_with_branch();
    let root = repo.root();
    let settings = Settings::default();
    let steps = timeline(root, &settings, 10).unwrap();
    assert_eq!(steps.len(), 1);
    repo.git(&["checkout", "-qf", "main"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "land", "work"]);
    let steps = timeline(root, &settings, 10).unwrap();
    assert_eq!(steps.len(), 2);
    assert!(steps[1].health.power() > steps[0].health.power());
    assert_eq!(steps, timeline(root, &settings, 10).unwrap());
    let since = Settings {
        since: Some(steps[1].commit[..12].to_string()),
        ..settings
    };
    assert_eq!(timeline(root, &since, 10).unwrap(), steps[1..]);
}
