use codling_core::History;
use codling_testing::TestRepo;

#[test]
fn follows_changes_to_each_function() {
    let plain = "def a():\n    x = 1\n\ndef b():\n    pass\n";
    let repo = TestRepo::with_commit(&[("a.py", plain)]);
    let commit = |source: &str, message: &str| {
        repo.write("a.py", source);
        repo.commit(message);
    };
    // Removing lines that look like patch headers must not confuse the parser.
    let tricky =
        "def a():\n    x = 1\n    '''\n-- b/z.py\n@@ -1 +1 @@\n'''\n\ndef b():\n    pass\n";
    commit(tricky, "more");
    commit(plain, "Fix a crash");
    let nested = "def a():\n    x = 1\n\ndef b():\n    def inner():\n        pass\n";
    commit(nested, "nest");
    commit(&nested.replace("pass", "return 1"), "prefix only");

    let history = History::read(repo.root(), "HEAD", 100).unwrap();
    let ages = |name: &str| -> Vec<(usize, bool)> {
        let touches = history.function("a.py", name);
        touches.iter().map(|t| (t.age, t.is_fix)).collect()
    };
    assert_eq!(ages("a"), [(2, true), (3, false)]);
    assert_eq!(ages("inner"), [(0, false), (1, false)]);
    assert!(history.function("a.py", "gone").is_empty());
    assert_eq!(history.file("a.py").len(), 5);
    assert_eq!(history.file("z.py").len(), 0);
}
