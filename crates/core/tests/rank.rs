use codling_core::{History, Language, Limits, Touch, cost, is_test, rank, scan};
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn tangled(name: &str, branches: usize) -> String {
    format!("def {name}(x):\n{}", "    if x: pass\n".repeat(branches))
}

#[test]
fn code_that_changes_often_outranks_worse_code_nobody_touches() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    fs::write(root.join("quiet.py"), tangled("quiet", 30)).unwrap();
    fs::write(root.join("fine.py"), "def fine(): pass\n").unwrap();
    fs::write(root.join("test_quiet_library.py"), "").unwrap();
    fs::write(root.join("test_busy.py"), tangled("test", 90)).unwrap();
    for i in 0..8 {
        let source = format!("{}# {i}\n", tangled("busy", 20));
        fs::write(root.join("busy.py"), source).unwrap();
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", "change"]);
    }

    let history = History::read(root, "HEAD", 1000).unwrap();
    assert!(!history.shallow);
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
fn recognizes_tests_by_path() {
    for path in [
        "a/tests/b.rs",
        "x_test.go",
        "a/b.spec.ts",
        "test_a.py",
        "k/gctesting/a.go",
    ] {
        assert!(is_test(path), "{path}");
    }
    for path in ["src/latest.rs", "contest/a.py", "src/attest.go"] {
        assert!(!is_test(path), "{path}");
    }
}

#[test]
fn follows_changes_to_each_function() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    let commit = |source: &str, message: &str| {
        fs::write(root.join("a.py"), source).unwrap();
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", message]);
    };
    let plain = "def a():\n    x = 1\n\ndef b():\n    pass\n";
    commit(plain, "start");
    // Removing lines that look like patch headers must not confuse the parser.
    let tricky =
        "def a():\n    x = 1\n    '''\n-- b/z.py\n@@ -1 +1 @@\n'''\n\ndef b():\n    pass\n";
    commit(tricky, "more");
    commit(plain, "Fix a crash");
    let nested = "def a():\n    x = 1\n\ndef b():\n    def inner():\n        pass\n";
    commit(nested, "nest");
    commit(&nested.replace("pass", "return 1"), "prefix only");

    let history = History::read(root, "HEAD", 100).unwrap();
    let ages = |name: &str| -> Vec<(usize, bool)> {
        let touches = history.function("a.py", name);
        touches.iter().map(|t| (t.age, t.fix)).collect()
    };
    assert_eq!(ages("a"), [(2, true), (3, false)]);
    assert_eq!(ages("inner"), [(0, false), (1, false)]);
    assert!(history.function("a.py", "gone").is_empty());
    assert_eq!(history.file("a.py").len(), 5);
    assert_eq!(history.file("z.py").len(), 0);
}

#[test]
fn recent_changes_to_the_function_itself_matter_most() {
    let at = |age| Touch {
        age,
        fix: false,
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
fn long_but_simple_functions_are_not_debt() {
    let debt = |branches, steps| {
        let source = tangled("a", branches) + &"    step()\n".repeat(steps);
        let file = codling_core::measure("a.py".into(), Language::Python, source.as_bytes());
        Limits::default().debt(&file.functions[0])
    };
    assert_eq!(debt(2, 200), 0);
    assert!(debt(8, 200) > 0);
}
